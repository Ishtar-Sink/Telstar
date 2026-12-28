use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// `f32` compartilhado com a linha de áudio sem trava.
#[derive(Debug, Default)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub fn new(value: f32) -> Self {
        Self(AtomicU32::new(value.to_bits()))
    }

    pub fn load(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }

    pub fn store(&self, value: f32) {
        self.0.store(value.to_bits(), Relaxed);
    }
}

/// Maior pico desde a última leitura.
#[derive(Debug, Default)]
pub struct PeakMeter(AtomicU32);

impl PeakMeter {
    /// `peak` precisa ser finito e não negativo: só assim a ordem dos bits é a ordem dos valores.
    pub fn record(&self, peak: f32) {
        self.0.fetch_max(peak.to_bits(), Relaxed);
    }

    pub fn take(&self) -> f32 {
        f32::from_bits(self.0.swap(0, Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meter_keeps_the_highest_peak_until_read() {
        let meter = PeakMeter::default();
        for peak in [0.1, 0.9, 0.4] {
            meter.record(peak);
        }
        assert_eq!(meter.take(), 0.9);
        assert_eq!(meter.take(), 0.0);
    }
}
