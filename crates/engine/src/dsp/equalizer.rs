use std::{f32::consts::PI, sync::OnceLock};

use telstar_core::{Bands, BAND_COUNT, BAND_FREQUENCIES};

use super::tail::cut_tail;
use crate::frame::{Frame, SAMPLE_RATE};

/// Largura de um terço de oitava: cada faixa encosta na vizinha.
const Q: f32 = 4.32;
/// A cada trecho destes, os ganhos andam um passo, para a troca de ajuste não estalar.
const STEP_FRAMES: usize = 8;
const STEP_DB: f32 = 0.1;
/// Quantas vezes a afinação corrige o próprio erro. Com três, sobra menos de 0,1 dB.
const TUNING_ROUNDS: usize = 3;
/// Ganho usado para medir o quanto uma faixa invade as outras, em dB.
const PROBE_DB: f32 = 6.0;

/// O que o filtro aplica para o som sair como o ajuste pede.
///
/// Os filtros de faixas vizinhas se somam: seis faixas em +6 dB dariam uns +10. A afinação desconta
/// essa soma. Fica fora da linha de áudio.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tuning {
    pub gains: Bands,
    /// Quanto o conjunto baixa, em dB, para o reforço não distorcer.
    pub headroom: f32,
}

impl Tuning {
    pub fn new(target: &Bands) -> Self {
        if target.iter().all(|gain| *gain == 0.0) {
            return Self::default();
        }
        let correction = correction();
        let mut gains = [0.0; BAND_COUNT];
        for _ in 0..TUNING_ROUNDS {
            let missing: Bands =
                std::array::from_fn(|band| target[band] - response(&gains, BAND_FREQUENCIES[band]));
            for (gain, row) in gains.iter_mut().zip(correction) {
                *gain += row.iter().zip(&missing).map(|(part, error)| part * error).sum::<f32>();
            }
        }
        Self { gains, headroom: target.iter().fold(0.0, |loudest, gain| gain.max(loudest)) }
    }
}

type Matrix = [Bands; BAND_COUNT];

/// Quanto mexer em cada faixa para corrigir um erro em cada frequência.
fn correction() -> &'static Matrix {
    static CORRECTION: OnceLock<Matrix> = OnceLock::new();
    CORRECTION.get_or_init(|| {
        invert(std::array::from_fn(|row| {
            std::array::from_fn(|band| {
                bell_response(BAND_FREQUENCIES[band], PROBE_DB, BAND_FREQUENCIES[row]) / PROBE_DB
            })
        }))
    })
}

/// Gauss-Jordan. A diagonal domina, então não precisa trocar linhas.
fn invert(mut matrix: Matrix) -> Matrix {
    let mut inverse: Matrix = std::array::from_fn(|row| {
        std::array::from_fn(|column| if row == column { 1.0 } else { 0.0 })
    });
    for pivot in 0..BAND_COUNT {
        let scale = 1.0 / matrix[pivot][pivot];
        let (source, result) =
            (matrix[pivot].map(|it| it * scale), inverse[pivot].map(|it| it * scale));
        for row in 0..BAND_COUNT {
            let factor = matrix[row][pivot];
            for column in 0..BAND_COUNT {
                matrix[row][column] -= factor * source[column];
                inverse[row][column] -= factor * result[column];
            }
        }
        (matrix[pivot], inverse[pivot]) = (source, result);
    }
    inverse
}

/// Resposta do conjunto numa frequência, em dB.
fn response(gains: &Bands, frequency: f32) -> f32 {
    let bands = gains.iter().zip(BAND_FREQUENCIES);
    bands.map(|(gain, center)| bell_response(center, *gain, frequency)).sum()
}

fn bell_response(center: f32, gain_db: f32, frequency: f32) -> f32 {
    let amplitude = decibels_to_gain(gain_db / 2.0);
    let ratio = warp(frequency) / warp(center);
    let damping = ratio / (Q * amplitude);
    let rest = (1.0 - ratio * ratio).powi(2);
    let boosted = rest + (damping * amplitude * amplitude).powi(2);
    10.0 * (boosted / (rest + damping * damping)).log10()
}

/// Frequência como o filtro digital a enxerga.
fn warp(frequency: f32) -> f32 {
    (PI * frequency / SAMPLE_RATE as f32).tan()
}

/// Equalizador gráfico de 31 faixas.
///
/// Subir uma faixa abaixa o conjunto na mesma medida: trocar de ajuste muda o timbre sem deixar o
/// som mais alto do que o original.
#[derive(Debug, Default)]
pub struct EqualizerFilter {
    bands: [Band; BAND_COUNT],
    headroom: f32,
}

impl EqualizerFilter {
    pub fn process(&mut self, block: &mut [Frame], target: &Tuning) {
        for part in block.chunks_mut(STEP_FRAMES) {
            for (index, band) in self.bands.iter_mut().enumerate() {
                band.approach(target.gains[index], BAND_FREQUENCIES[index]);
            }
            self.headroom = step_towards(self.headroom, target.headroom);
            for band in self.bands.iter_mut().filter(|band| band.gain_db != 0.0) {
                part.iter_mut().for_each(|frame| *frame = band.filter.process(*frame));
                cut_tail(band.filter.memory.as_flattened_mut());
            }
            if self.headroom > 0.0 {
                let gain = decibels_to_gain(-self.headroom);
                part.iter_mut().for_each(|frame| *frame = frame.map(|sample| sample * gain));
            }
        }
    }
}

fn step_towards(current: f32, target: f32) -> f32 {
    current + (target - current).clamp(-STEP_DB, STEP_DB)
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
        self.gain_db = step_towards(self.gain_db, target_db);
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
        let g = warp(frequency);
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

    use telstar_core::built_in_presets;

    use super::*;

    const LENGTH: usize = SAMPLE_RATE;

    fn tone(frequency: f32) -> Vec<Frame> {
        let sample = |index| (TAU * frequency * index as f32 / SAMPLE_RATE as f32).sin();
        (0..LENGTH).map(|index| [sample(index), sample(index)]).collect()
    }

    fn flat() -> Bands {
        [0.0; BAND_COUNT]
    }

    fn band_at(frequency: f32) -> usize {
        BAND_FREQUENCIES.iter().position(|center| *center == frequency).unwrap()
    }

    /// Quanto o tom mudou, em dB, depois de o filtro assentar.
    fn measured(target: &Bands, frequency: f32) -> f32 {
        let mut block = tone(frequency);
        EqualizerFilter::default().process(&mut block, &Tuning::new(target));
        let settled = &block[LENGTH / 2..];
        let power = settled.iter().map(|frame| frame[0] * frame[0]).sum::<f32>();
        10.0 * (2.0 * power / settled.len() as f32).log10()
    }

    #[test]
    fn a_flat_equalizer_never_touches_the_sound() {
        let mut block = tone(440.0);
        EqualizerFilter::default().process(&mut block, &Tuning::new(&flat()));
        assert_eq!(block, tone(440.0));
    }

    #[test]
    fn silence_empties_the_filter_instead_of_slowing_it_down() {
        let rock = built_in_presets().into_iter().find(|it| it.id == "rock").unwrap();
        let tuning = Tuning::new(&rock.bands);
        let mut filter = EqualizerFilter::default();
        filter.process(&mut tone(440.0), &tuning);
        (0..20).for_each(|_| filter.process(&mut vec![[0.0; 2]; LENGTH], &tuning));
        assert!(filter.bands.iter().all(|band| band.filter.memory == [[0.0; 2]; 2]));
    }

    #[test]
    fn a_band_changes_its_own_region_and_a_boost_lowers_the_rest() {
        let mut target = flat();
        target[band_at(1_000.0)] = -12.0;
        assert!((measured(&target, 1_000.0) + 12.0).abs() < 0.2);
        assert!(measured(&target, 1_250.0).abs() < 0.2, "a vizinha fica no lugar");
        target[band_at(1_000.0)] = 6.0;
        assert!(measured(&target, 1_000.0).abs() < 0.2);
        assert!((measured(&target, 63.0) + 6.0).abs() < 0.2);
    }

    #[test]
    fn every_built_in_preset_sounds_like_its_curve() {
        for preset in built_in_presets() {
            let tuning = Tuning::new(&preset.bands);
            for (wanted, frequency) in preset.bands.iter().zip(BAND_FREQUENCIES) {
                let error = response(&tuning.gains, frequency) - wanted;
                assert!(error.abs() < 0.1, "{} em {frequency} Hz: {error} dB", preset.id);
            }
        }
        // A conta e o filtro de verdade precisam concordar.
        let rock = built_in_presets().into_iter().find(|it| it.id == "rock").unwrap();
        let headroom = Tuning::new(&rock.bands).headroom;
        for frequency in [63.0, 500.0, 4_000.0, 16_000.0] {
            let wanted = rock.bands[band_at(frequency)] - headroom;
            assert!((measured(&rock.bands, frequency) - wanted).abs() < 0.2);
        }
    }

    #[test]
    fn changing_presets_does_not_click_and_going_back_to_flat_restores_the_sound() {
        let original = tone(100.0);
        let mut block = original.clone();
        let mut filter = EqualizerFilter::default();
        let (first, rest) = block.split_at_mut(LENGTH / 4);
        let (second, third) = rest.split_at_mut(LENGTH / 4);
        // Oitavas alternadas, no extremo.
        let zigzag = |side: f32| {
            Tuning::new(&std::array::from_fn(|band| if band / 3 % 2 == 0 { side } else { -side }))
        };
        filter.process(first, &zigzag(12.0));
        filter.process(second, &zigzag(-12.0));
        filter.process(third, &Tuning::new(&flat()));
        // Um tom de 100 Hz anda 0,013 por amostra; um estalo passaria muito disso.
        let jump = block.windows(2).fold(0f32, |jump, it| jump.max((it[1][0] - it[0][0]).abs()));
        assert!(jump < 0.06, "salto de {jump}");
        assert_eq!(block[LENGTH * 3 / 4..], original[LENGTH * 3 / 4..]);
    }
}
