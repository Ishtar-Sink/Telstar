use crate::frame::{milliseconds, SAMPLE_RATE};

/// Uma vez aberto, o gate só fecha este tanto abaixo do limiar, para não tremer na fronteira.
const HYSTERESIS_DB: f32 = 6.0;
const HOLD: usize = milliseconds(200);
const ATTACK: usize = milliseconds(5);
const RELEASE: usize = milliseconds(120);
const ENVELOPE_SECONDS: f32 = 0.02;

/// Silencia o microfone quando ninguém fala.
#[derive(Debug)]
pub struct NoiseGate {
    open_level: f32,
    close_level: f32,
    envelope: f32,
    envelope_decay: f32,
    hold: usize,
    gain: f32,
}

impl NoiseGate {
    pub fn new(threshold_db: f32) -> Self {
        let mut gate = Self {
            open_level: 0.0,
            close_level: 0.0,
            envelope: 0.0,
            envelope_decay: (-1.0 / (ENVELOPE_SECONDS * SAMPLE_RATE as f32)).exp(),
            hold: 0,
            gain: 0.0,
        };
        gate.set_threshold(threshold_db);
        gate
    }

    pub fn set_threshold(&mut self, threshold_db: f32) {
        self.open_level = db_to_linear(threshold_db);
        self.close_level = db_to_linear(threshold_db - HYSTERESIS_DB);
    }

    pub fn is_open(&self) -> bool {
        self.hold > 0
    }

    /// Com `enabled` falso o gate só abre, no mesmo passo suave, e deixa tudo passar.
    pub fn process(&mut self, sample: f32, enabled: bool) -> f32 {
        self.envelope = sample.abs().max(self.envelope * self.envelope_decay);
        if self.envelope >= self.open_level || (self.is_open() && self.envelope >= self.close_level)
        {
            self.hold = HOLD;
        } else {
            self.hold = self.hold.saturating_sub(1);
        }
        self.gain = if self.is_open() || !enabled {
            (self.gain + 1.0 / ATTACK as f32).min(1.0)
        } else {
            (self.gain - 1.0 / RELEASE as f32).max(0.0)
        };
        sample * self.gain
    }
}

fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(gate: &mut NoiseGate, level_db: f32, ms: usize, enabled: bool) -> f32 {
        let amplitude = db_to_linear(level_db);
        let length = milliseconds(ms);
        (0..length)
            .map(|index| {
                let output = gate.process(amplitude * (index as f32 * 0.1).sin(), enabled);
                if index + 480 > length {
                    output.abs()
                } else {
                    0.0
                }
            })
            .fold(0.0, f32::max)
    }

    #[test]
    fn opens_for_speech_and_closes_for_noise() {
        let mut gate = NoiseGate::new(-40.0);
        assert_eq!(tone(&mut gate, -60.0, 500, true), 0.0);
        assert!(tone(&mut gate, -20.0, 100, true) > 0.09);
        assert!(tone(&mut gate, -60.0, 100, true) > 0.0009, "o hold segura o fim da fala");
        assert_eq!(tone(&mut gate, -60.0, 600, true), 0.0);
    }

    #[test]
    fn hysteresis_keeps_an_open_gate_open_just_below_the_threshold() {
        let mut gate = NoiseGate::new(-40.0);
        assert_eq!(tone(&mut gate, -43.0, 500, true), 0.0);
        tone(&mut gate, -30.0, 100, true);
        assert!(tone(&mut gate, -43.0, 1000, true) > 0.006);
    }

    #[test]
    fn a_disabled_gate_lets_everything_through() {
        let mut gate = NoiseGate::new(-20.0);
        assert!(tone(&mut gate, -60.0, 100, false) > 0.0009);
    }
}
