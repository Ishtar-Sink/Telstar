use nnnoiseless::DenoiseState;

use super::{Voice, BLOCK};

const _: () = assert!(BLOCK == DenoiseState::<'static>::FRAME_SIZE);
/// O RNNoise trabalha na escala de inteiros de 16 bits.
const SCALE: f32 = 32_768.0;

/// RNNoise: gasta quase nada e atrasa a voz em um bloco.
pub struct Light {
    state: Box<DenoiseState<'static>>,
    is_warm: bool,
}

impl Light {
    pub const DELAY: usize = 1;

    pub fn new() -> Self {
        Self { state: DenoiseState::new(), is_warm: false }
    }

    pub fn rest(&mut self) {
        self.is_warm = false;
    }

    /// O primeiro bloco depois de um descanso ainda traz resto do uso anterior, e não sai.
    pub fn process(&mut self, input: &Voice) -> Option<Voice> {
        let mut cleaned = [0.0; BLOCK];
        self.state.process_frame(&mut cleaned, &input.map(|sample| sample * SCALE));
        let was_warm = std::mem::replace(&mut self.is_warm, true);
        was_warm.then(|| cleaned.map(|sample| sample / SCALE))
    }
}
