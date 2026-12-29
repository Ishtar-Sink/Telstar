//! Tratamento da voz: redução de ruído, gate e volta ao estéreo.

use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering::Relaxed},
    Arc,
};

use telstar_core::{MicrophoneProcessing, SuppressionModel};

use crate::{
    atomic::AtomicF32,
    dsp::gate::NoiseGate,
    frame::Frame,
    noise::{self, NoiseSuppressor, Suppression, BLOCK},
};

/// Ajustes trocados com o som correndo.
#[derive(Debug)]
pub struct MicrophoneSettings {
    noise_suppression: AtomicBool,
    suppression_model: AtomicU8,
    /// Sem ninguém ouvindo, o modelo leve basta: ele mantém a barra de nível e gasta quase nada.
    is_heard: AtomicBool,
    suppression_strength: AtomicF32,
    gate_enabled: AtomicBool,
    gate_threshold_db: AtomicF32,
}

impl MicrophoneSettings {
    pub fn new(processing: &MicrophoneProcessing) -> Self {
        noise::prepare(processing.suppression_model);
        Self {
            noise_suppression: AtomicBool::new(processing.noise_suppression),
            suppression_model: AtomicU8::new(processing.suppression_model as u8),
            is_heard: AtomicBool::new(true),
            suppression_strength: AtomicF32::new(processing.suppression_strength),
            gate_enabled: AtomicBool::new(processing.gate_enabled),
            gate_threshold_db: AtomicF32::new(processing.gate_threshold_db),
        }
    }

    pub fn update(&self, processing: &MicrophoneProcessing) {
        noise::prepare(processing.suppression_model);
        self.noise_suppression.store(processing.noise_suppression, Relaxed);
        self.suppression_model.store(processing.suppression_model as u8, Relaxed);
        self.suppression_strength.store(processing.suppression_strength);
        self.gate_enabled.store(processing.gate_enabled, Relaxed);
        self.gate_threshold_db.store(processing.gate_threshold_db);
    }

    pub fn set_heard(&self, is_heard: bool) {
        self.is_heard.store(is_heard, Relaxed);
    }

    fn model_in_use(&self) -> SuppressionModel {
        let chosen = self.suppression_model.load(Relaxed);
        [SuppressionModel::Advanced, SuppressionModel::Nvidia]
            .into_iter()
            .find(|model| self.is_heard.load(Relaxed) && *model as u8 == chosen)
            .unwrap_or(SuppressionModel::Light)
    }
}

/// Um bloco pronto para as mesas e o que o gate viu nele.
pub struct TreatedBlock {
    pub frames: [Frame; BLOCK],
    /// Pico da voz antes do gate.
    pub voice_peak: f32,
    pub is_open: bool,
}

pub struct MicrophoneChain {
    settings: Arc<MicrophoneSettings>,
    suppressor: NoiseSuppressor,
    gate: NoiseGate,
    /// Deixa o som passar cru, para comparar.
    is_bypassed: bool,
    pending: [f32; BLOCK],
    pending_length: usize,
}

impl MicrophoneChain {
    pub fn new(settings: Arc<MicrophoneSettings>) -> Self {
        let gate = NoiseGate::new(settings.gate_threshold_db.load());
        Self {
            settings,
            suppressor: NoiseSuppressor::new(),
            gate,
            is_bypassed: false,
            pending: [0.0; BLOCK],
            pending_length: 0,
        }
    }

    pub fn set_bypass(&mut self, is_bypassed: bool) {
        self.is_bypassed = is_bypassed;
    }

    /// Junta a entrada em blocos do tamanho que a redução de ruído usa e entrega cada bloco pronto a `emit`.
    pub fn process(&mut self, input: &[Frame], mut emit: impl FnMut(&TreatedBlock)) {
        for frame in input {
            self.pending[self.pending_length] = (frame[0] + frame[1]) / 2.0;
            self.pending_length += 1;
            if self.pending_length == BLOCK {
                self.pending_length = 0;
                emit(&self.process_block());
            }
        }
    }

    fn suppression(&self) -> Suppression {
        Suppression {
            model: self.settings.model_in_use(),
            strength: self.settings.suppression_strength.load(),
        }
    }

    fn process_block(&mut self) -> TreatedBlock {
        let is_on = |setting: &AtomicBool| setting.load(Relaxed) && !self.is_bypassed;
        let suppression = is_on(&self.settings.noise_suppression).then(|| self.suppression());
        let gate_enabled = is_on(&self.settings.gate_enabled);

        let voice = self.suppressor.process(&self.pending, suppression);
        self.gate.set_threshold(self.settings.gate_threshold_db.load());
        TreatedBlock {
            voice_peak: voice.iter().fold(0.0, |peak, sample| peak.max(sample.abs())),
            frames: voice.map(|sample| [self.gate.process(sample, gate_enabled); 2]),
            is_open: !gate_enabled || self.gate.is_open(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{allocation_guard::assert_no_allocation, noise::wait_until_ready};

    fn settings(noise_suppression: bool, gate_enabled: bool) -> MicrophoneProcessing {
        MicrophoneProcessing {
            noise_suppression,
            gate_enabled,
            gate_threshold_db: -40.0,
            ..Default::default()
        }
    }

    struct Bench {
        chain: MicrophoneChain,
        settings: Arc<MicrophoneSettings>,
        seed: u32,
    }

    impl Bench {
        fn new(processing: MicrophoneProcessing) -> Self {
            let settings = Arc::new(MicrophoneSettings::new(&processing));
            Self { chain: MicrophoneChain::new(settings.clone()), settings, seed: 7 }
        }

        fn run(&mut self, frames: usize, mut signal: impl FnMut(usize) -> f32) -> Vec<Frame> {
            let input: Vec<Frame> = (0..frames).map(|index| [signal(index); 2]).collect();
            let mut output = Vec::new();
            // Pacotes de tamanho torto, como os de alguns dispositivos.
            for packet in input.chunks(441) {
                self.chain.process(packet, |block| output.extend_from_slice(&block.frames));
            }
            output
        }

        fn noise(&mut self, frames: usize) -> Vec<Frame> {
            let mut seed = self.seed;
            let output = self.run(frames, |_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed as f32 / (1u32 << 31) as f32 - 1.0) * 0.05
            });
            self.seed = seed;
            output
        }
    }

    fn rms(frames: &[Frame]) -> f32 {
        (frames.iter().map(|frame| frame[0] * frame[0]).sum::<f32>() / frames.len() as f32).sqrt()
    }

    #[test]
    fn untreated_voice_passes_in_whole_blocks() {
        let mut bench = Bench::new(settings(false, false));
        let output = bench.run(4800, |_| 0.25);
        assert_eq!(output.len(), 4800);
        assert_eq!(output[4799], [0.25; 2]);
    }

    #[test]
    fn suppression_removes_steady_noise() {
        let raw = rms(&Bench::new(settings(false, false)).noise(240_000)[192_000..]);
        let clean = rms(&Bench::new(settings(true, false)).noise(240_000)[192_000..]);
        assert!(clean < raw / 5.0, "{clean} contra {raw}");
    }

    #[test]
    fn the_advanced_model_removes_far_more_noise() {
        wait_until_ready();
        let level = |suppression_model| {
            let processing = MicrophoneProcessing { suppression_model, ..settings(true, false) };
            rms(&Bench::new(processing).noise(240_000)[192_000..])
        };
        let (light, advanced) = (level(SuppressionModel::Light), level(SuppressionModel::Advanced));
        assert!(advanced < light / 5.0, "{advanced} contra {light}");
    }

    #[test]
    fn without_listeners_the_light_model_takes_over() {
        for model in [SuppressionModel::Advanced, SuppressionModel::Nvidia] {
            let processing =
                MicrophoneProcessing { suppression_model: model, ..settings(true, false) };
            let bench = Bench::new(processing);
            assert_eq!(bench.settings.model_in_use(), model);
            bench.settings.set_heard(false);
            assert_eq!(bench.settings.model_in_use(), SuppressionModel::Light);
            bench.settings.set_heard(true);
            assert_eq!(bench.settings.model_in_use(), model);
        }
    }

    /// Fora do Windows o componente nunca existe, como num computador sem ele.
    #[test]
    #[cfg(not(windows))]
    fn without_the_nvidia_component_the_light_model_holds() {
        let level = |suppression_model| {
            let processing = MicrophoneProcessing { suppression_model, ..settings(true, false) };
            rms(&Bench::new(processing).noise(240_000)[192_000..])
        };
        assert_eq!(level(SuppressionModel::Nvidia), level(SuppressionModel::Light));
    }

    #[test]
    fn strength_sets_how_much_noise_stays() {
        let level = |suppression_strength| {
            let processing = MicrophoneProcessing { suppression_strength, ..settings(true, false) };
            rms(&Bench::new(processing).noise(240_000)[192_000..])
        };
        let raw = rms(&Bench::new(settings(false, false)).noise(240_000)[192_000..]);
        assert!((level(0.0) / raw - 1.0).abs() < 0.02, "sem força, o som fica como era");
        assert!((0.15..0.45).contains(&(level(0.5) / raw)), "{}", level(0.5) / raw);
        assert!(level(1.0) < level(0.5));
    }

    #[test]
    fn settings_change_while_running_without_clicks() {
        let mut bench = Bench::new(settings(false, false));
        let tone = |index: usize| 0.3 * (index as f32 * std::f32::consts::TAU / 240.0).sin();
        let mut output = bench.run(9_600, tone);
        wait_until_ready();
        for (suppression, gate) in [(true, false), (false, true), (true, true), (false, false)] {
            for (suppression_model, suppression_strength) in [
                (SuppressionModel::Light, 1.0),
                (SuppressionModel::Advanced, 1.0),
                (SuppressionModel::Advanced, 0.3),
                (SuppressionModel::Light, 0.3),
            ] {
                let processing = MicrophoneProcessing {
                    suppression_model,
                    suppression_strength,
                    ..settings(suppression, gate)
                };
                bench.settings.update(&processing);
                output.extend(bench.run(9_600, tone));
            }
        }
        let step =
            output.windows(2).map(|pair| (pair[1][0] - pair[0][0]).abs()).fold(0.0, f32::max);
        assert!(step < 0.03, "{step}");
    }

    #[test]
    fn the_chain_never_allocates_after_the_first_block() {
        let mut bench = Bench::new(settings(true, true));
        let packet = [[0.1; 2]; 480];
        bench.chain.process(&packet, |_| {});
        assert_no_allocation(|| (0..50).for_each(|_| bench.chain.process(&packet, |_| {})));
    }
}
