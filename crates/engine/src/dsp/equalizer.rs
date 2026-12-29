use std::f32::consts::PI;

use telstar_core::{Bands, BAND_COUNT, BAND_FREQUENCIES};

use crate::frame::{Frame, SAMPLE_RATE};

/// Largura de uma oitava: cada faixa encosta na vizinha.
const Q: f32 = 1.41;
/// A cada trecho destes, os ganhos andam um passo, para a troca de ajuste não estalar.
const STEP_FRAMES: usize = 8;
const STEP_DB: f32 = 0.1;

/// Equalizador gráfico de dez faixas.
///
/// Subir uma faixa abaixa o conjunto na mesma medida: trocar de ajuste muda o timbre sem deixar o
/// som mais alto do que o original.
#[derive(Debug, Default)]
pub struct EqualizerFilter {
    bands: [Band; BAND_COUNT],
}

impl EqualizerFilter {
    pub fn process(&mut self, block: &mut [Frame], target: &Bands) {
        for part in block.chunks_mut(STEP_FRAMES) {
            for (index, band) in self.bands.iter_mut().enumerate() {
                band.approach(target[index], BAND_FREQUENCIES[index]);
            }
            let loudest = self.bands.iter().fold(0f32, |loudest, band| loudest.max(band.gain_db));
            for band in self.bands.iter_mut().filter(|band| band.gain_db != 0.0) {
                part.iter_mut().for_each(|frame| *frame = band.filter.process(*frame));
            }
            if loudest > 0.0 {
                let headroom = decibels_to_gain(-loudest);
                part.iter_mut().for_each(|frame| *frame = frame.map(|sample| sample * headroom));
            }
        }
    }
}

#[derive(Debug, Default)]
struct Band {
    gain_db: f32,
    filter: Peaking,
}

impl Band {
    fn approach(&mut self, target_db: f32, frequency: f32) {
        if self.gain_db == target_db {
            return;
        }
        self.gain_db += (target_db - self.gain_db).clamp(-STEP_DB, STEP_DB);
        if self.gain_db == 0.0 {
            self.filter = Peaking::default();
        } else {
            self.filter.tune(frequency, self.gain_db);
        }
    }
}

/// Filtro de sino de Andrew Simper ("Solving the continuous SVF equations"). Ao contrário do biquad
/// comum, não estala quando o ganho muda com som passando.
#[derive(Debug, Default)]
struct Peaking {
    a: [f32; 3],
    band_mix: f32,
    memory: [[f32; 2]; 2],
}

impl Peaking {
    /// Mantém a memória: o som em andamento continua sem emenda.
    fn tune(&mut self, frequency: f32, gain_db: f32) {
        let amplitude = decibels_to_gain(gain_db / 2.0);
        let g = (PI * frequency / SAMPLE_RATE as f32).tan();
        let k = 1.0 / (Q * amplitude);
        let first = 1.0 / (1.0 + g * (g + k));
        self.a = [first, g * first, g * g * first];
        self.band_mix = k * (amplitude * amplitude - 1.0);
    }

    fn process(&mut self, frame: Frame) -> Frame {
        std::array::from_fn(|side| {
            let [first, second] = &mut self.memory[side];
            let input = frame[side];
            let rest = input - *second;
            let band = self.a[0] * *first + self.a[1] * rest;
            let low = *second + self.a[1] * *first + self.a[2] * rest;
            *first = 2.0 * band - *first;
            *second = 2.0 * low - *second;
            input + self.band_mix * band
        })
    }
}

fn decibels_to_gain(decibels: f32) -> f32 {
    10f32.powf(decibels / 20.0)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    const LENGTH: usize = SAMPLE_RATE;

    fn tone(frequency: f32) -> Vec<Frame> {
        let sample = |index| (TAU * frequency * index as f32 / SAMPLE_RATE as f32).sin();
        (0..LENGTH).map(|index| [sample(index), sample(index)]).collect()
    }

    /// Quanto o tom mudou, em dB, depois de o filtro assentar.
    fn response(target: &Bands, frequency: f32) -> f32 {
        let mut block = tone(frequency);
        EqualizerFilter::default().process(&mut block, target);
        let peak = block[LENGTH / 2..].iter().fold(0f32, |peak, frame| peak.max(frame[0].abs()));
        20.0 * peak.log10()
    }

    #[test]
    fn a_flat_equalizer_never_touches_the_sound() {
        let mut block = tone(440.0);
        EqualizerFilter::default().process(&mut block, &[0.0; BAND_COUNT]);
        assert_eq!(block, tone(440.0));
    }

    #[test]
    fn a_band_changes_its_own_region_and_a_boost_lowers_the_rest() {
        let mut target = [0.0; BAND_COUNT];
        target[5] = -12.0;
        assert!((response(&target, 1_000.0) + 12.0).abs() < 0.2);
        assert!(response(&target, 64.0).abs() < 0.2);
        target[5] = 6.0;
        assert!(response(&target, 1_000.0).abs() < 0.2);
        assert!((response(&target, 64.0) + 6.0).abs() < 0.2);
    }

    #[test]
    fn changing_presets_does_not_click_and_going_back_to_flat_restores_the_sound() {
        let original = tone(100.0);
        let mut block = original.clone();
        let mut filter = EqualizerFilter::default();
        let (first, rest) = block.split_at_mut(LENGTH / 4);
        let (second, third) = rest.split_at_mut(LENGTH / 4);
        filter.process(first, &[12.0, -12.0, 12.0, -12.0, 12.0, -12.0, 12.0, -12.0, 12.0, -12.0]);
        filter.process(second, &[-12.0, 12.0, -12.0, 12.0, -12.0, 12.0, -12.0, 12.0, -12.0, 12.0]);
        filter.process(third, &[0.0; BAND_COUNT]);
        // Um tom de 100 Hz anda 0,013 por amostra; um estalo passaria muito disso.
        let jump = block.windows(2).fold(0f32, |jump, it| jump.max((it[1][0] - it[0][0]).abs()));
        assert!(jump < 0.06, "salto de {jump}");
        assert_eq!(block[LENGTH * 3 / 4..], original[LENGTH * 3 / 4..]);
    }
}
