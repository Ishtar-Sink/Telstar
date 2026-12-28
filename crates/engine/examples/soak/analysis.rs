use std::f64::consts::TAU;

use crate::loopback::Packet;

const SAMPLE_RATE: f64 = 48_000.0;

/// Anula os tons conhecidos: o que sobra são emendas malfeitas, falhas e ruído.
pub struct GlitchDetector {
    notches: Vec<Notch>,
    tones: Vec<ToneMeter>,
    /// Amplitude esperada de cada tom.
    amplitude: f64,
    pub samples: usize,
    pub glitches: usize,
    pub worst_residual: f64,
    pub discontinuities: usize,
    last_glitch: usize,
    /// Segundos desde o começo da análise, das primeiras falhas.
    pub glitch_times: Vec<f64>,
}

impl GlitchDetector {
    /// Fração da amplitude de um tom a partir da qual o resíduo conta como falha.
    const THRESHOLD: f64 = 0.01;
    /// A própria captura de conferência começa com uns 30 ms de silêncio.
    const SETTLING: usize = 4_800;

    pub fn new(frequencies: &[f64], amplitude: f64) -> Self {
        Self {
            notches: frequencies.iter().map(|it| Notch::new(*it)).collect(),
            tones: frequencies.iter().map(|it| ToneMeter::new(*it)).collect(),
            amplitude,
            samples: 0,
            glitches: 0,
            worst_residual: 0.0,
            discontinuities: 0,
            last_glitch: 0,
            glitch_times: Vec::new(),
        }
    }

    pub fn push(&mut self, packet: &Packet) {
        self.discontinuities += usize::from(packet.is_discontinuous && self.samples > 0);
        for sample in packet.samples {
            let sample = f64::from(*sample);
            let residual = self.notches.iter_mut().fold(sample, |value, it| it.process(value));
            self.samples += 1;
            if self.samples <= Self::SETTLING {
                continue;
            }
            self.tones.iter_mut().for_each(|tone| tone.push(sample));
            let relative = residual.abs() / self.amplitude;
            self.worst_residual = self.worst_residual.max(relative);
            if relative > Self::THRESHOLD {
                // Uma falha dura várias amostras; conta uma por 10 ms.
                if self.glitches == 0 || self.samples - self.last_glitch > 480 {
                    self.glitches += 1;
                    if self.glitch_times.len() < 10 {
                        self.glitch_times.push(self.samples as f64 / SAMPLE_RATE);
                    }
                }
                self.last_glitch = self.samples;
            }
        }
    }

    /// Menor e maior nível de cada tom, segundo a segundo, em relação ao esperado.
    pub fn level_ranges(&self) -> Vec<(f64, f64)> {
        self.tones
            .iter()
            .map(|tone| (tone.lowest / self.amplitude, tone.highest / self.amplitude))
            .collect()
    }
}

struct Notch {
    coefficient: f64,
    history: [f64; 2],
}

impl Notch {
    fn new(frequency: f64) -> Self {
        Self { coefficient: 2.0 * (TAU * frequency / SAMPLE_RATE).cos(), history: [0.0; 2] }
    }

    fn process(&mut self, sample: f64) -> f64 {
        let output = sample - self.coefficient * self.history[0] + self.history[1];
        self.history = [sample, self.history[0]];
        output
    }
}

/// Amplitude de um tom por janela de um segundo.
struct ToneMeter {
    frequency: f64,
    index: usize,
    sum: [f64; 2],
    lowest: f64,
    highest: f64,
}

impl ToneMeter {
    fn new(frequency: f64) -> Self {
        Self { frequency, index: 0, sum: [0.0; 2], lowest: f64::MAX, highest: 0.0 }
    }

    fn push(&mut self, sample: f64) {
        let (sin, cos) = (TAU * self.frequency * self.index as f64 / SAMPLE_RATE).sin_cos();
        self.sum[0] += sample * sin;
        self.sum[1] += sample * cos;
        self.index += 1;
        if self.index == SAMPLE_RATE as usize {
            let amplitude = self.sum[0].hypot(self.sum[1]) * 2.0 / SAMPLE_RATE;
            self.lowest = self.lowest.min(amplitude);
            self.highest = self.highest.max(amplitude);
            self.index = 0;
            self.sum = [0.0; 2];
        }
    }
}

/// Anota quando cada pulso começa.
#[derive(Default)]
pub struct OnsetDetector {
    threshold: f32,
    quiet_samples: usize,
    /// Em milissegundos no relógio do Windows.
    pub onsets: Vec<f64>,
}

impl OnsetDetector {
    pub fn new(amplitude: f64) -> Self {
        Self { threshold: amplitude as f32 / 2.0, ..Self::default() }
    }

    pub fn push(&mut self, packet: &Packet) {
        for (index, sample) in packet.samples.iter().enumerate() {
            if sample.abs() < self.threshold {
                self.quiet_samples += 1;
                continue;
            }
            if self.quiet_samples > 4_800 {
                let offset_ms = index as f64 * 1_000.0 / SAMPLE_RATE;
                self.onsets.push(packet.timestamp as f64 / 10_000.0 + offset_ms);
            }
            self.quiet_samples = 0;
        }
    }
}

/// Atrasos entre cada pulso original e o mesmo pulso na saída, em ordem crescente.
pub fn delays(original: &OnsetDetector, output: &OnsetDetector) -> Vec<f64> {
    let mut delays: Vec<f64> = original
        .onsets
        .iter()
        .filter_map(|start| {
            let delay = output.onsets.iter().map(|onset| onset - start).find(|it| *it > -20.0)?;
            (delay < 250.0).then_some(delay)
        })
        .collect();
    delays.sort_by(f64::total_cmp);
    delays
}
