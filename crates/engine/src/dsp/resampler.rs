use std::{f64::consts::PI, sync::LazyLock};

use crate::frame::{Frame, SILENCE};

pub const TAPS: usize = 16;
const PHASES: usize = 256;
const KAISER_BETA: f64 = 6.0;

type Kernel = [f32; TAPS];

/// Um filtro por fração de amostra. Interpolação linear ou cúbica abafaria os agudos num vaivém
/// lento, conforme a fração caminha com a diferença entre os relógios.
static KERNELS: LazyLock<Vec<Kernel>> =
    LazyLock::new(|| (0..=PHASES).map(|phase| kernel(phase as f64 / PHASES as f64)).collect());

/// Reamostrador para razões muito próximas de 1, usado só para casar relógios.
pub struct Resampler {
    kernels: &'static [Kernel],
    /// Histórico gravado duas vezes, para a janela mais recente ser sempre contígua.
    history: [Frame; TAPS * 2],
    head: usize,
    position: f64,
}

impl Default for Resampler {
    fn default() -> Self {
        Self { kernels: &KERNELS, history: [SILENCE; TAPS * 2], head: 0, position: 0.0 }
    }
}

impl Resampler {
    pub fn push(&mut self, frame: Frame) {
        self.history[self.head] = frame;
        self.history[self.head + TAPS] = frame;
        self.head = (self.head + 1) % TAPS;
    }

    /// Próximo quadro de saída, avançando `step` quadros da entrada. Devolve `None` se `pull` não
    /// tiver o que entregar; a chamada seguinte retoma do mesmo ponto.
    pub fn next(&mut self, step: f64, mut pull: impl FnMut() -> Option<Frame>) -> Option<Frame> {
        while self.position >= 1.0 {
            self.push(pull()?);
            self.position -= 1.0;
        }
        let frame = self.interpolate();
        self.position += step;
        Some(frame)
    }

    fn interpolate(&self) -> Frame {
        let scaled = self.position * PHASES as f64;
        let phase = scaled as usize;
        let blend = (scaled - phase as f64) as f32;
        let (near, far) = (&self.kernels[phase], &self.kernels[phase + 1]);
        let window = &self.history[self.head..self.head + TAPS];
        let mut output = SILENCE;
        for ((frame, near), far) in window.iter().zip(near).zip(far) {
            let weight = near + (far - near) * blend;
            output[0] += frame[0] * weight;
            output[1] += frame[1] * weight;
        }
        output
    }
}

/// Seno cardinal com janela de Kaiser, centrado entre as amostras do meio.
fn kernel(fraction: f64) -> Kernel {
    let center = (TAPS / 2 - 1) as f64 + fraction;
    let half_width = (TAPS / 2) as f64;
    let weights: [f64; TAPS] = std::array::from_fn(|tap| {
        let distance = tap as f64 - center;
        let edge = (1.0 - (distance / half_width).powi(2)).max(0.0);
        sinc(distance) * bessel_i0(KAISER_BETA * edge.sqrt())
    });
    let sum: f64 = weights.iter().sum();
    weights.map(|weight| (weight / sum) as f32)
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

fn bessel_i0(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..32 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worst_error(frequency: f64, step: f64) -> f64 {
        let angular = 2.0 * PI * frequency / 48_000.0;
        let mut resampler = Resampler::default();
        let mut input = 0..;
        let mut pull = || {
            let sample = (angular * input.next().unwrap() as f64).sin() as f32;
            Some([sample, -sample])
        };
        (0..TAPS).for_each(|_| resampler.push(pull().unwrap()));
        // Com o histórico cheio de 0..TAPS, a posição 0 aponta para a amostra TAPS/2 - 1.
        let start = (TAPS / 2 - 1) as f64;
        (0..48_000)
            .map(|index| {
                let expected = (angular * (start + index as f64 * step)).sin();
                let [left, right] = resampler.next(step, &mut pull).unwrap();
                assert_eq!(left, -right);
                (left as f64 - expected).abs()
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn follows_a_sine_at_drifting_rates() {
        for step in [1.0, 1.0002, 0.9998, 1.005] {
            assert!(worst_error(1_000.0, step) < 0.001);
            assert!(worst_error(15_000.0, step) < 0.03);
        }
    }

    #[test]
    fn resumes_where_it_stopped_when_input_runs_out() {
        let mut resampler = Resampler::default();
        assert!(resampler.next(1.0, || None).is_some());
        assert!(resampler.next(1.0, || None).is_none());
        assert!(resampler.next(1.0, || Some([1.0; 2])).is_some());
    }
}
