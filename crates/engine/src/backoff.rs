use std::time::{Duration, Instant};

const FIRST_DELAY: Duration = Duration::from_millis(500);
const MAX_DELAY: Duration = Duration::from_secs(4);

/// Espera crescente entre tentativas. A primeira é imediata.
#[derive(Debug, Default)]
pub struct Backoff {
    failures: u32,
    retry_at: Option<Instant>,
}

impl Backoff {
    pub fn is_ready(&self, now: Instant) -> bool {
        self.retry_at.is_none_or(|retry_at| now >= retry_at)
    }

    pub fn record_failure(&mut self, now: Instant) {
        let delay = FIRST_DELAY.saturating_mul(1 << self.failures.min(8));
        self.failures += 1;
        self.retry_at = Some(now + delay.min(MAX_DELAY));
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_longer_after_each_failure_up_to_the_limit() {
        let now = Instant::now();
        let mut backoff = Backoff::default();
        assert!(backoff.is_ready(now));

        backoff.record_failure(now);
        assert!(!backoff.is_ready(now));
        assert!(backoff.is_ready(now + FIRST_DELAY));

        for _ in 0..50 {
            backoff.record_failure(now);
        }
        assert!(!backoff.is_ready(now + MAX_DELAY / 2));
        assert!(backoff.is_ready(now + MAX_DELAY));

        backoff.reset();
        assert!(backoff.is_ready(now));
    }
}
