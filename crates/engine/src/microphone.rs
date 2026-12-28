//! Tratamento da voz: redução de ruído, gate e volta ao estéreo.

use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    Arc,
};

use nnnoiseless::DenoiseState;
use telstar_core::MicrophoneProcessing;

use crate::{
    atomic::AtomicF32,
    dsp::{crossfade::Crossfade, gate::NoiseGate},
    frame::Frame,
};

const BLOCK: usize = DenoiseState::<'static>::FRAME_SIZE;
/// O RNNoise trabalha na escala de inteiros de 16 bits.
const RNNOISE_SCALE: f32 = 32_768.0;

/// Ajustes trocados com o som correndo.
#[derive(Debug)]
pub struct MicrophoneSettings {
    noise_suppression: AtomicBool,
    gate_enabled: AtomicBool,
    gate_threshold_db: AtomicF32,
}

impl MicrophoneSettings {
    pub fn new(processing: &MicrophoneProcessing) -> Self {
        Self {
            noise_suppression: AtomicBool::new(processing.noise_suppression),
            gate_enabled: AtomicBool::new(processing.gate_enabled),
            gate_threshold_db: AtomicF32::new(processing.gate_threshold_db),
        }
    }

    pub fn update(&self, processing: &MicrophoneProcessing) {
        self.noise_suppression.store(processing.noise_suppression, Relaxed);
        self.gate_enabled.store(processing.gate_enabled, Relaxed);
        self.gate_threshold_db.store(processing.gate_threshold_db);
    }
}

pub struct MicrophoneChain {
    settings: Arc<MicrophoneSettings>,
    suppressor: NoiseSuppressor,
    gate: NoiseGate,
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
            pending: [0.0; BLOCK],
            pending_length: 0,
        }
    }

    /// Junta a entrada em blocos do tamanho do RNNoise e entrega cada bloco pronto a `emit`.
    pub fn process(&mut self, input: &[Frame], mut emit: impl FnMut(&[Frame])) {
        for frame in input {
            self.pending[self.pending_length] = (frame[0] + frame[1]) / 2.0;
            self.pending_length += 1;
            if self.pending_length == BLOCK {
                self.pending_length = 0;
                emit(&self.process_block());
            }
        }
    }

    fn process_block(&mut self) -> [Frame; BLOCK] {
        let voice =
            self.suppressor.process(&self.pending, self.settings.noise_suppression.load(Relaxed));
        self.gate.set_threshold(self.settings.gate_threshold_db.load());
        let gate_enabled = self.settings.gate_enabled.load(Relaxed);
        voice.map(|sample| [self.gate.process(sample, gate_enabled); 2])
    }
}

struct NoiseSuppressor {
    state: Box<DenoiseState<'static>>,
    was_enabled: bool,
    was_clean: bool,
    /// O RNNoise atrasa o som em um bloco, então ligar e desligar precisa de emenda.
    fade: Crossfade,
}

impl NoiseSuppressor {
    fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            was_enabled: false,
            was_clean: false,
            fade: Crossfade::default(),
        }
    }

    fn process(&mut self, input: &[f32; BLOCK], enabled: bool) -> [f32; BLOCK] {
        let mut cleaned = [0.0; BLOCK];
        if enabled {
            let scaled = input.map(|sample| sample * RNNOISE_SCALE);
            self.state.process_frame(&mut cleaned, &scaled);
        }
        // O primeiro bloco depois de ligar ainda traz resto do uso anterior: passa o original.
        let is_clean = enabled && self.was_enabled;
        self.was_enabled = enabled;
        if is_clean != self.was_clean {
            self.was_clean = is_clean;
            self.fade.begin();
        }
        let output = if is_clean { cleaned.map(|sample| sample / RNNOISE_SCALE) } else { *input };
        output.map(|sample| self.fade.process([sample; 2])[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allocation_guard::assert_no_allocation;

    fn settings(noise_suppression: bool, gate_enabled: bool) -> MicrophoneProcessing {
        MicrophoneProcessing { noise_suppression, gate_enabled, gate_threshold_db: -40.0 }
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
                self.chain.process(packet, |block| output.extend_from_slice(block));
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
    fn settings_change_while_running_without_clicks() {
        let mut bench = Bench::new(settings(false, false));
        let tone = |index: usize| 0.3 * (index as f32 * std::f32::consts::TAU / 240.0).sin();
        let mut output = bench.run(9_600, tone);
        for (suppression, gate) in [(true, false), (false, true), (true, true), (false, false)] {
            bench.settings.update(&settings(suppression, gate));
            output.extend(bench.run(9_600, tone));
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
