//! Teste do microfone: grava um trecho cru e o toca em repetição com os ajustes atuais.
//!
//! O [`TestDeck`] mora na linha do microfone e segue o relógio dela. A gravação só existe na
//! memória e some junto com ele.

use std::{
    sync::{
        atomic::{
            AtomicBool, AtomicU8,
            Ordering::{Acquire, Relaxed, Release},
        },
        Arc,
    },
    time::Duration,
};

use telstar_core::{MicrophoneTestAction, MicrophoneTestPhase, MicrophoneTestStatus};

use crate::{
    atomic::{AtomicF32, PeakMeter},
    frame::{milliseconds, Frame},
    microphone::{MicrophoneChain, MicrophoneSettings, TreatedBlock},
    status::Pulse,
};

const MAX_RECORDING: usize = milliseconds(8_000);
/// As pontas somem aos poucos, para a repetição não estalar.
const EDGE: usize = milliseconds(10);
/// Um teste esquecido para sozinho depois deste tanto de som.
const MAX_PLAYBACK: usize = milliseconds(120_000);

/// A tela consulta várias vezes por segundo; depois deste tempo, ela fechou.
const SCREEN_LIMIT: Duration = Duration::from_secs(2);

const NO_REQUEST: u8 = 0;
const RECORD: u8 = 1;
const PLAY: u8 = 2;
const STOP: u8 = 3;

/// O que o teste divide entre quem o controla e a linha do microfone.
#[derive(Debug, Default)]
pub struct MicrophoneTest {
    request: AtomicU8,
    treated: AtomicBool,
    phase: AtomicU8,
    has_recording: AtomicBool,
    progress: AtomicF32,
    voice: PeakMeter,
    is_open: AtomicBool,
    /// Bate a cada consulta da tela de ajustes.
    screen: Pulse,
}

impl MicrophoneTest {
    /// A tela de ajustes está aberta, e mostra a voz ao vivo.
    pub fn is_watched(&self) -> bool {
        self.screen.is_alive(SCREEN_LIMIT)
    }

    pub fn control(&self, action: MicrophoneTestAction) {
        let request = match action {
            MicrophoneTestAction::Record => {
                self.treated.store(true, Relaxed);
                RECORD
            }
            MicrophoneTestAction::Play { treated } => {
                self.treated.store(treated, Relaxed);
                PLAY
            }
            MicrophoneTestAction::Stop => STOP,
        };
        self.request.store(request, Release);
    }

    pub fn status(&self) -> MicrophoneTestStatus {
        self.screen.beat();
        MicrophoneTestStatus {
            phase: match self.phase.load(Relaxed) {
                RECORD => MicrophoneTestPhase::Recording,
                PLAY => MicrophoneTestPhase::Playing,
                _ => MicrophoneTestPhase::Idle,
            },
            treated: self.treated.load(Relaxed),
            has_recording: self.has_recording.load(Relaxed),
            progress: self.progress.load(),
            voice_level: self.voice.take(),
            is_open: self.is_open.load(Relaxed),
        }
    }

    fn observe(&self, block: &TreatedBlock) {
        self.voice.record(block.voice_peak);
        self.is_open.store(block.is_open, Relaxed);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Recording,
    Playing { position: usize, played: usize },
}

pub struct TestDeck {
    test: Arc<MicrophoneTest>,
    chain: MicrophoneChain,
    recording: Vec<f32>,
    phase: Phase,
}

impl TestDeck {
    pub fn new(test: Arc<MicrophoneTest>, settings: Arc<MicrophoneSettings>) -> Self {
        test.request.store(NO_REQUEST, Relaxed);
        Self {
            test,
            chain: MicrophoneChain::new(settings),
            recording: Vec::with_capacity(MAX_RECORDING),
            phase: Phase::Idle,
        }
    }

    /// Mostra a voz ao vivo, salvo enquanto a gravação toca: aí o medidor é dela.
    pub fn observe_live(&self, block: &TreatedBlock) {
        if !matches!(self.phase, Phase::Playing { .. }) {
            self.test.observe(block);
        }
    }

    /// Avança o teste pelo tempo de um pacote cru do microfone.
    pub fn process(&mut self, packet: &[Frame], mut emit: impl FnMut(&[Frame])) {
        self.take_request();
        match self.phase {
            Phase::Idle => {}
            Phase::Recording => self.record(packet),
            Phase::Playing { position, played } => {
                self.play(position, played, packet.len(), &mut emit);
            }
        }
        self.publish();
    }

    fn take_request(&mut self) {
        match self.test.request.swap(NO_REQUEST, Acquire) {
            RECORD => {
                self.recording.clear();
                self.phase = Phase::Recording;
            }
            PLAY if !matches!(self.phase, Phase::Playing { .. }) => self.start_playing(),
            STOP => {
                self.soften_new_recording();
                self.phase = Phase::Idle;
            }
            _ => {}
        }
    }

    fn record(&mut self, packet: &[Frame]) {
        let room = MAX_RECORDING - self.recording.len();
        let mono = packet.iter().take(room).map(|[left, right]| (left + right) / 2.0);
        self.recording.extend(mono);
        if self.recording.len() == MAX_RECORDING {
            self.start_playing();
        }
    }

    fn start_playing(&mut self) {
        self.soften_new_recording();
        self.phase = if self.recording.is_empty() {
            Phase::Idle
        } else {
            Phase::Playing { position: 0, played: 0 }
        };
    }

    fn soften_new_recording(&mut self) {
        if self.phase != Phase::Recording {
            return;
        }
        let edge = EDGE.min(self.recording.len() / 2);
        for index in 0..edge {
            let gain = index as f32 / edge as f32;
            let last = self.recording.len() - 1 - index;
            self.recording[index] *= gain;
            self.recording[last] *= gain;
        }
    }

    fn play(
        &mut self,
        mut position: usize,
        played: usize,
        frames: usize,
        emit: &mut impl FnMut(&[Frame]),
    ) {
        self.chain.set_bypass(!self.test.treated.load(Relaxed));
        for _ in 0..frames {
            let sample = self.recording[position];
            position = (position + 1) % self.recording.len();
            self.chain.process(&[[sample; 2]], |block| {
                self.test.observe(block);
                emit(&block.frames);
            });
        }
        let played = played + frames;
        self.phase =
            if played < MAX_PLAYBACK { Phase::Playing { position, played } } else { Phase::Idle };
    }

    fn publish(&self) {
        let recorded = self.recording.len();
        let (phase, progress) = match self.phase {
            Phase::Idle => (NO_REQUEST, 0.0),
            Phase::Recording => (RECORD, recorded as f32 / MAX_RECORDING as f32),
            Phase::Playing { position, .. } => (PLAY, position as f32 / recorded as f32),
        };
        self.test.phase.store(phase, Relaxed);
        self.test.progress.store(progress);
        let has_recording = recorded > 0 && self.phase != Phase::Recording;
        self.test.has_recording.store(has_recording, Relaxed);
    }
}

impl Drop for TestDeck {
    fn drop(&mut self) {
        self.recording.clear();
        self.phase = Phase::Idle;
        self.publish();
        self.test.is_open.store(false, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use telstar_core::MicrophoneProcessing;

    use super::*;
    use crate::allocation_guard::assert_no_allocation;

    const PACKET: usize = milliseconds(10);

    struct Bench {
        test: Arc<MicrophoneTest>,
        deck: TestDeck,
    }

    impl Bench {
        fn new(processing: MicrophoneProcessing) -> Self {
            let test = Arc::new(MicrophoneTest::default());
            let settings = Arc::new(MicrophoneSettings::new(&processing));
            Self { deck: TestDeck::new(test.clone(), settings), test }
        }

        fn run(&mut self, ms: usize, level: f32) -> Vec<Frame> {
            let mut output = Vec::new();
            for _ in 0..milliseconds(ms) / PACKET {
                let packet = [[level; 2]; PACKET];
                self.deck.process(&packet, |frames| output.extend_from_slice(frames));
            }
            output
        }

        fn phase(&self) -> MicrophoneTestPhase {
            self.test.status().phase
        }
    }

    /// Só o gate, com o limiar acima do som gravado: a versão tratada sai muda.
    fn closed_gate() -> MicrophoneProcessing {
        MicrophoneProcessing {
            noise_suppression: false,
            gate_enabled: true,
            gate_threshold_db: -10.0,
            ..Default::default()
        }
    }

    fn peak(frames: &[Frame]) -> f32 {
        frames.iter().flatten().fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    #[test]
    fn records_and_then_repeats_the_treated_version() {
        let mut bench = Bench::new(closed_gate());
        assert!(bench.run(100, 0.1).is_empty(), "sem teste, nada toca");

        bench.test.control(MicrophoneTestAction::Record);
        assert!(bench.run(4_000, 0.1).is_empty(), "gravando, nada toca");
        assert_eq!(bench.phase(), MicrophoneTestPhase::Recording);
        assert!((bench.test.status().progress - 0.5).abs() < 0.01);
        bench.run(4_000, 0.1);
        assert_eq!(bench.phase(), MicrophoneTestPhase::Playing);
        assert!(bench.test.status().has_recording);

        assert_eq!(peak(&bench.run(9_000, 0.9)), 0.0, "o gate fecha para a gravação");
        assert!(!bench.test.status().is_open);
        bench.test.control(MicrophoneTestAction::Play { treated: false });
        let original = bench.run(9_000, 0.9);
        assert!((peak(&original) - 0.1).abs() < 1e-4, "toca a gravação, e não a voz ao vivo");
    }

    #[test]
    fn stops_early_keeps_the_recording_and_can_play_again() {
        let mut bench = Bench::new(closed_gate());
        bench.test.control(MicrophoneTestAction::Record);
        bench.run(500, 0.1);
        bench.test.control(MicrophoneTestAction::Stop);
        assert!(bench.run(100, 0.1).is_empty());
        assert!(bench.test.status().has_recording);

        bench.test.control(MicrophoneTestAction::Play { treated: false });
        assert!(peak(&bench.run(500, 0.0)) > 0.09);
    }

    #[test]
    fn playing_without_a_recording_does_nothing() {
        let mut bench = Bench::new(closed_gate());
        bench.test.control(MicrophoneTestAction::Play { treated: true });
        assert!(bench.run(100, 0.1).is_empty());
        assert_eq!(bench.phase(), MicrophoneTestPhase::Idle);
    }

    #[test]
    fn a_forgotten_test_stops_by_itself() {
        let mut bench = Bench::new(closed_gate());
        bench.test.control(MicrophoneTestAction::Record);
        bench.run(8_000, 0.1);
        bench.run(121_000, 0.0);
        assert_eq!(bench.phase(), MicrophoneTestPhase::Idle);
    }

    #[test]
    fn losing_the_microphone_ends_the_test() {
        let mut bench = Bench::new(closed_gate());
        bench.test.control(MicrophoneTestAction::Record);
        bench.run(500, 0.1);
        let test = bench.test.clone();
        drop(bench);
        assert_eq!(test.status().phase, MicrophoneTestPhase::Idle);
        assert!(!test.status().has_recording);
    }

    #[test]
    fn the_test_never_allocates() {
        let mut bench = Bench::new(MicrophoneProcessing::default());
        // As tabelas do RNNoise nascem no primeiro uso; no app, a voz ao vivo já as criou.
        let settings = Arc::new(MicrophoneSettings::new(&MicrophoneProcessing::default()));
        MicrophoneChain::new(settings).process(&[[0.1; 2]; PACKET], |_| {});
        bench.test.control(MicrophoneTestAction::Record);
        let packet = [[0.1; 2]; PACKET];
        assert_no_allocation(|| (0..900).for_each(|_| bench.deck.process(&packet, |_| {})));
        assert_eq!(bench.phase(), MicrophoneTestPhase::Playing);
    }
}
