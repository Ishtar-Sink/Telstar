//! Tons em arquivos WAV e a análise do que voltou.

use std::{f64::consts::TAU, fs, io, path::Path};

const SAMPLE_RATE: u32 = 48_000;
const RATE: f64 = SAMPLE_RATE as f64;
/// Nestes trechos cabem voltas inteiras de todos os tons, e um não aparece na medida do outro. São
/// curtos para tolerar a pequena mudança de velocidade com que o motor acerta os relógios.
const WINDOW: usize = SAMPLE_RATE as usize / 50;
const SILENCE: usize = SAMPLE_RATE as usize / 10;

pub fn write_tone(path: &Path, frequency: f64, amplitude: f64, seconds: u32) -> io::Result<()> {
    write(path, seconds, |index| amplitude * (TAU * frequency * index as f64 / RATE).sin())
}

/// Um estalo de 5 ms a cada meio segundo.
pub fn write_pulses(path: &Path, amplitude: f64, seconds: u32) -> io::Result<()> {
    write(path, seconds, |index| if index % 24_000 < 240 { amplitude } else { 0.0 })
}

fn write(path: &Path, seconds: u32, sample: impl Fn(u32) -> f64) -> io::Result<()> {
    let count = seconds * SAMPLE_RATE;
    let size = count * 4;
    let mut file = Vec::with_capacity(size as usize + 44);
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    for value in [1_u16, 2] {
        file.extend(value.to_le_bytes());
    }
    file.extend(SAMPLE_RATE.to_le_bytes());
    file.extend((SAMPLE_RATE * 4).to_le_bytes());
    for value in [4_u16, 16] {
        file.extend(value.to_le_bytes());
    }
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for index in 0..count {
        let value = ((sample(index) * 32_767.0).round() as i16).to_le_bytes();
        file.extend(value);
        file.extend(value);
    }
    fs::write(path, file)
}

pub struct Recording {
    channels: [Vec<f64>; 2],
}

impl Recording {
    /// Lê um WAV de 16 bits em estéreo.
    pub fn read(path: &Path) -> io::Result<Self> {
        let file = fs::read(path)?;
        let start =
            file.windows(4).position(|name| name == b"data").map_or(file.len(), |at| at + 8);
        let mut channels = [Vec::new(), Vec::new()];
        for (index, sample) in file[start.min(file.len())..].as_chunks::<2>().0.iter().enumerate() {
            let sample = f64::from(i16::from_le_bytes(*sample)) / 32_768.0;
            channels[index % 2].push(sample);
        }
        Ok(Self { channels })
    }

    pub fn seconds(&self) -> f64 {
        self.channels[0].len() as f64 / RATE
    }

    /// Amplitude mediana do tom.
    pub fn level(&self, frequency: f64) -> f64 {
        let mut levels: Vec<_> = self.levels(frequency).collect();
        levels.sort_by(f64::total_cmp);
        levels.get(levels.len() / 2).copied().unwrap_or(f64::NAN)
    }

    /// Milissegundos em que o tom foge de `expected`, por uma falha ou um salto.
    pub fn disturbed_ms(&self, frequency: f64, expected: f64, tolerance: f64) -> usize {
        let is_disturbed = |level: &f64| (level - expected).abs() > tolerance;
        self.levels(frequency).filter(is_disturbed).count() * WINDOW * 1_000 / SAMPLE_RATE as usize
    }

    fn levels(&self, frequency: f64) -> impl Iterator<Item = f64> + '_ {
        // O começo da gravação ainda não tem som.
        let start = (SAMPLE_RATE as usize / 2).min(self.channels[0].len());
        let windows = self.channels[0][start..].as_chunks::<WINDOW>().0;
        windows.iter().map(move |window| amplitude(window, frequency))
    }

    /// Instantes em que há som acima de `threshold` depois de ao menos 100 ms de silêncio.
    fn onsets(&self, channel: usize, threshold: f64) -> Vec<usize> {
        let mut quiet = 0;
        let mut onsets = Vec::new();
        for (index, sample) in self.channels[channel].iter().enumerate() {
            if sample.abs() < threshold {
                quiet += 1;
                continue;
            }
            if quiet > SILENCE {
                onsets.push(index);
            }
            quiet = 0;
        }
        onsets
    }

    /// Atraso, em milissegundos, do canal direito em relação ao esquerdo, em ordem crescente.
    pub fn delays(&self, thresholds: [f64; 2]) -> Vec<f64> {
        let [left, right] = [0, 1].map(|channel| self.onsets(channel, thresholds[channel]));
        let mut delays: Vec<_> = left
            .iter()
            .filter_map(|start| {
                let delay = right.iter().find(|onset| *onset >= start)? - start;
                (delay < 12_000).then_some(delay as f64 * 1_000.0 / RATE)
            })
            .collect();
        delays.sort_by(f64::total_cmp);
        delays
    }
}

fn amplitude(samples: &[f64], frequency: f64) -> f64 {
    let (mut sine, mut cosine) = (0.0, 0.0);
    for (index, sample) in samples.iter().enumerate() {
        let (sin, cos) = (TAU * frequency * index as f64 / RATE).sin_cos();
        sine += sample * sin;
        cosine += sample * cos;
    }
    sine.hypot(cosine) * 2.0 / samples.len() as f64
}
