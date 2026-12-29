use crate::frame::milliseconds;

const RAMP: usize = milliseconds(10);

/// Ganho que caminha até o alvo em linha reta, para o controle deslizante não chiar.
#[derive(Debug)]
pub struct SmoothedGain {
    current: f32,
    target: f32,
    step: f32,
    remaining: usize,
}

impl SmoothedGain {
    pub fn new(gain: f32) -> Self {
        Self { current: gain, target: gain, step: 0.0, remaining: 0 }
    }

    pub fn set_target(&mut self, target: f32) {
        if target != self.target {
            self.target = target;
            self.step = (target - self.current) / RAMP as f32;
            self.remaining = RAMP;
        }
    }

    /// Já chegou a `gain` e não vai a lugar nenhum.
    pub fn is_settled_at(&self, gain: f32) -> bool {
        self.remaining == 0 && self.current == gain
    }

    pub fn advance(&mut self) -> f32 {
        if self.remaining > 0 {
            self.remaining -= 1;
            self.current = if self.remaining == 0 { self.target } else { self.current + self.step };
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaches_the_target_exactly_and_without_jumps() {
        let mut gain = SmoothedGain::new(0.0);
        gain.set_target(1.0);
        let mut previous = 0.0;
        for _ in 0..RAMP {
            let current = gain.advance();
            assert!(current - previous < 0.01);
            previous = current;
        }
        assert_eq!(gain.advance(), 1.0);
    }
}
