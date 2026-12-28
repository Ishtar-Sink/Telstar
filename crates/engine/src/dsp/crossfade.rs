use crate::frame::{milliseconds, Frame, SILENCE};

const LENGTH: usize = milliseconds(5);

/// Emenda dois trechos que não se continuam: desce do último valor emitido enquanto o trecho novo
/// sobe. Serve igual para parar, recomeçar e pular som, sem estalo.
#[derive(Debug)]
pub struct Crossfade {
    last: Frame,
    held: Frame,
    remaining: usize,
}

impl Default for Crossfade {
    fn default() -> Self {
        Self { last: SILENCE, held: SILENCE, remaining: 0 }
    }
}

impl Crossfade {
    /// O próximo quadro começa um trecho novo.
    pub fn begin(&mut self) {
        self.held = self.last;
        self.remaining = LENGTH;
    }

    pub fn is_active(&self) -> bool {
        self.remaining > 0
    }

    pub fn process(&mut self, frame: Frame) -> Frame {
        self.last = if self.remaining == 0 {
            frame
        } else {
            let progress = 1.0 - self.remaining as f32 / LENGTH as f32;
            let rise = progress * progress * (3.0 - 2.0 * progress);
            self.remaining -= 1;
            [0, 1].map(|side| self.held[side] * (1.0 - rise) + frame[side] * rise)
        };
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_becomes_a_ramp() {
        let mut fade = Crossfade::default();
        let mut previous = fade.process([0.8, -0.8]);
        fade.begin();
        for _ in 0..LENGTH + 10 {
            let frame = fade.process([-0.8, 0.8]);
            assert!((frame[0] - previous[0]).abs() < 0.02);
            previous = frame;
        }
        assert_eq!(previous, [-0.8, 0.8]);
        assert!(!fade.is_active());
    }
}
