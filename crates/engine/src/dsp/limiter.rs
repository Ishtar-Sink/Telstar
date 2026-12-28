use crate::frame::{Frame, SAMPLE_RATE};

const RELEASE_SECONDS: f32 = 0.15;

/// Última defesa antes da caixa: nada passa de 1,0.
///
/// Abaixo do teto o som sai intacto. Acima, o ganho desce na hora e volta devagar, o que distorce
/// bem menos do que cortar cada onda.
#[derive(Debug)]
pub struct Limiter {
    envelope: f32,
    release: f32,
}

impl Default for Limiter {
    fn default() -> Self {
        Self { envelope: 0.0, release: (-1.0 / (RELEASE_SECONDS * SAMPLE_RATE as f32)).exp() }
    }
}

impl Limiter {
    pub fn process(&mut self, frame: Frame) -> Frame {
        if !frame[0].is_finite() || !frame[1].is_finite() {
            return [0.0; 2];
        }
        let peak = frame[0].abs().max(frame[1].abs());
        self.envelope = peak.max(self.envelope * self.release);
        let gain = 1.0 / self.envelope.max(1.0);
        frame.map(|sample| (sample * gain).clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_sound_is_untouched() {
        let mut limiter = Limiter::default();
        assert_eq!(limiter.process([1.0, -0.5]), [1.0, -0.5]);
    }

    #[test]
    fn nothing_leaves_above_full_scale() {
        let mut limiter = Limiter::default();
        for index in 0..10_000 {
            let sample = 6.0 * (index as f32 * 0.05).sin();
            let [left, right] = limiter.process([sample, -sample]);
            assert!(left.abs() <= 1.0 && right.abs() <= 1.0);
        }
    }

    #[test]
    fn invalid_samples_do_not_poison_the_next_ones() {
        let mut limiter = Limiter::default();
        assert_eq!(limiter.process([f32::NAN, 0.2]), [0.0; 2]);
        assert_eq!(limiter.process([0.0, f32::INFINITY]), [0.0; 2]);
        assert_eq!(limiter.process([0.3, 0.3]), [0.3, 0.3]);
    }
}
