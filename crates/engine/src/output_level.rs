//! Quanto som deixar pronto no dispositivo.

use crate::frame::milliseconds;

/// Folga além do que o Windows consome de uma vez, para diferenças de relógio e de despertar.
const MARGIN: usize = milliseconds(2);
const INCREMENT: usize = milliseconds(5);

/// Encher o buffer todo custaria um período a mais de atraso. Este nível começa no mínimo seguro
/// e só cresce se o dispositivo chegar a secar.
pub struct OutputLevel {
    target: usize,
    capacity: usize,
}

impl OutputLevel {
    pub fn new(period: usize, capacity: usize) -> Self {
        Self { target: (period + MARGIN).min(capacity), capacity }
    }

    /// Quadros a escrever com `queued` ainda esperando no dispositivo.
    pub fn missing(&self, queued: usize) -> usize {
        self.target.saturating_sub(queued)
    }

    pub fn grow(&mut self) {
        self.target = (self.target + INCREMENT).min(self.capacity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_one_period_and_a_small_margin() {
        let level = OutputLevel::new(480, 1056);
        assert_eq!(level.missing(0), 480 + MARGIN);
        assert_eq!(level.missing(MARGIN), 480);
        assert_eq!(level.missing(1056), 0);
    }

    #[test]
    fn grows_after_running_dry_up_to_the_device_buffer() {
        let mut level = OutputLevel::new(480, 1056);
        level.grow();
        assert_eq!(level.missing(0), 480 + MARGIN + INCREMENT);
        (0..10).for_each(|_| level.grow());
        assert_eq!(level.missing(0), 1056);
    }

    #[test]
    fn never_asks_for_more_than_a_small_buffer_holds() {
        assert_eq!(OutputLevel::new(480, 500).missing(0), 500);
    }
}
