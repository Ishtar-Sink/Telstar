//! Nivelador: aproxima o som baixo e o alto de um mesmo programa.
//!
//! Mede o volume percebido (LUFS, ITU-R BS.1770) e caminha até o ganho que o levaria ao alvo. A
//! força diz quanto desse ganho vale: 0 não toca no som e 1 deixa tudo no mesmo nível.

use super::{smoothed_gain::SmoothedGain, tail::cut_tail};
use crate::frame::{Frame, SAMPLE_RATE};

const TARGET_LUFS: f32 = -20.0;
const MAX_BOOST_DB: f32 = 15.0;
const MAX_CUT_DB: f32 = 30.0;
/// Abaixo disto não há programa, só fundo: o ganho espera em vez de amplificar chiado.
const SILENCE_LUFS: f32 = -45.0;
/// Uma sílaba forte passa do nível médio sem ser um som mais alto.
const SYLLABLE_DB: f32 = 4.0;

const FAST_SECONDS: f32 = 0.01;
const SLOW_SECONDS: f32 = 0.4;
const ATTACK_SECONDS: f32 = 0.003;
const RELEASE_DB_PER_SECOND: f32 = 8.0;
/// De quantos em quantos quadros o ganho é recalculado.
const STEP: usize = 16;

#[derive(Debug)]
pub struct Leveler {
    weighting: [KWeighting; 2],
    fast: f32,
    slow: f32,
    fast_rate: f32,
    slow_rate: f32,
    attack_rate: f32,
    correction_db: f32,
    strength: SmoothedGain,
    gain: f32,
    gain_step: f32,
    until_update: usize,
}

impl Default for Leveler {
    fn default() -> Self {
        Self {
            weighting: Default::default(),
            fast: 0.0,
            slow: 0.0,
            fast_rate: smoothing(FAST_SECONDS, 1),
            slow_rate: smoothing(SLOW_SECONDS, 1),
            attack_rate: smoothing(ATTACK_SECONDS, STEP),
            correction_db: 0.0,
            strength: SmoothedGain::new(0.0),
            gain: 1.0,
            gain_step: 0.0,
            until_update: 0,
        }
    }
}

impl Leveler {
    pub fn process(&mut self, block: &mut [Frame], strength: f32) {
        self.strength.set_target(strength);
        if self.strength.is_settled_at(0.0) && self.gain == 1.0 && self.gain_step == 0.0 {
            // Ao ligar de novo, a medida antiga não vale mais.
            if self.slow != 0.0 {
                *self = Self::default();
            }
            return;
        }
        for frame in block {
            self.measure(*frame);
            let strength = self.strength.advance();
            if self.until_update == 0 {
                self.until_update = STEP;
                self.update_correction();
                self.cut_tails();
                let target = decibels_to_gain(self.correction_db * strength);
                self.gain_step = (target - self.gain) / STEP as f32;
                if strength == 0.0 && self.gain_step.abs() < 1e-6 {
                    (self.gain, self.gain_step) = (1.0, 0.0);
                }
            }
            self.until_update -= 1;
            self.gain += self.gain_step;
            *frame = frame.map(|sample| sample * self.gain);
        }
    }

    fn measure(&mut self, frame: Frame) {
        let energy: f32 = self
            .weighting
            .iter_mut()
            .zip(frame)
            .map(|(filter, sample)| filter.process(sample).powi(2))
            .sum();
        self.fast += self.fast_rate * (energy - self.fast);
        self.slow += self.slow_rate * (energy - self.slow);
    }

    fn cut_tails(&mut self) {
        for filter in &mut self.weighting {
            cut_tail(filter.shelf.iter_mut().chain(&mut filter.high_pass));
        }
        cut_tail([&mut self.fast, &mut self.slow]);
    }

    fn update_correction(&mut self) {
        let (fast, slow) = (loudness(self.fast), loudness(self.slow));
        let level = slow.max(fast - SYLLABLE_DB);
        let target = (TARGET_LUFS - level).clamp(-MAX_CUT_DB, MAX_BOOST_DB);
        if target < self.correction_db {
            self.correction_db += self.attack_rate * (target - self.correction_db);
        } else if fast > SILENCE_LUFS {
            let step = RELEASE_DB_PER_SECOND * STEP as f32 / SAMPLE_RATE as f32;
            self.correction_db = target.min(self.correction_db + step);
        }
    }
}

/// Peso de cada nova medida numa média que esquece o passado em `seconds`.
fn smoothing(seconds: f32, frames: usize) -> f32 {
    1.0 - (-(frames as f32) / (seconds * SAMPLE_RATE as f32)).exp()
}

fn loudness(energy: f32) -> f32 {
    10.0 * energy.max(1e-12).log10() - 0.691
}

fn decibels_to_gain(decibels: f32) -> f32 {
    10f32.powf(decibels / 20.0)
}

/// Filtro que imita o ouvido, com os coeficientes da BS.1770 para 48 kHz: reforça os agudos e
/// ignora os graves profundos.
#[derive(Debug, Default)]
struct KWeighting {
    shelf: [f32; 2],
    high_pass: [f32; 2],
}

impl KWeighting {
    fn process(&mut self, sample: f32) -> f32 {
        let shelf = [1.535_124_9, -2.691_696_2, 1.198_392_8, -1.690_659_3, 0.732_480_8];
        let high_pass = [1.0, -2.0, 1.0, -1.990_047_5, 0.990_072_25];
        let boosted = biquad(sample, shelf, &mut self.shelf);
        biquad(boosted, high_pass, &mut self.high_pass)
    }
}

/// Forma direta II transposta.
fn biquad(input: f32, [b0, b1, b2, a1, a2]: [f32; 5], memory: &mut [f32; 2]) -> f32 {
    let output = b0 * input + memory[0];
    memory[0] = b1 * input - a1 * output + memory[1];
    memory[1] = b2 * input - a2 * output;
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{allocation_guard::assert_no_allocation, frame::milliseconds};

    /// Tom de 1 kHz com esta medida em LUFS nos dois lados.
    fn tone(lufs: f32, ms: usize) -> Vec<Frame> {
        let amplitude = decibels_to_gain(lufs);
        (0..milliseconds(ms))
            .map(|index| {
                let phase = index as f32 * std::f32::consts::TAU / 48.0;
                [amplitude * phase.sin(); 2]
            })
            .collect()
    }

    fn measured(block: &[Frame]) -> f32 {
        let mut weighting = KWeighting::default();
        let energy: f32 = block.iter().map(|frame| 2.0 * weighting.process(frame[0]).powi(2)).sum();
        loudness(energy / block.len() as f32)
    }

    fn end(block: &[Frame]) -> f32 {
        measured(&block[block.len() - milliseconds(200)..])
    }

    fn run(leveler: &mut Leveler, mut block: Vec<Frame>, strength: f32) -> Vec<Frame> {
        block.chunks_mut(480).for_each(|part| leveler.process(part, strength));
        block
    }

    #[test]
    fn the_meter_reads_the_reference_tone() {
        // 1 kHz a 0 dBFS nos dois lados: 0 LUFS, pela BS.1770.
        assert!((measured(&tone(-23.0, 1000)) + 23.0).abs() < 0.2);
    }

    #[test]
    fn silence_empties_the_filters_instead_of_slowing_them_down() {
        let mut leveler = Leveler::default();
        run(&mut leveler, tone(-12.0, 500), 0.5);
        run(&mut leveler, vec![[0.0; 2]; milliseconds(30_000)], 0.5);
        for KWeighting { shelf, high_pass } in &leveler.weighting {
            assert_eq!((shelf, high_pass), (&[0.0; 2], &[0.0; 2]));
        }
        assert_eq!((leveler.fast, leveler.slow), (0.0, 0.0));
    }

    #[test]
    fn without_strength_the_sound_is_untouched() {
        let original = tone(-12.0, 500);
        assert_eq!(run(&mut Leveler::default(), original.clone(), 0.0), original);
    }

    #[test]
    fn strength_sets_how_much_of_the_difference_stays() {
        for (strength, expected) in [(0.25, 15.0), (0.5, 10.0), (1.0, 0.0)] {
            let mut leveler = Leveler::default();
            let quiet = end(&run(&mut leveler, tone(-32.0, 4000), strength));
            let loud = end(&run(&mut leveler, tone(-12.0, 4000), strength));
            let difference = loud - quiet;
            assert!((difference - expected).abs() < 0.5, "{strength}: {difference}");
        }
    }

    #[test]
    fn a_loud_entrance_is_held_within_a_tenth_of_a_second() {
        let mut leveler = Leveler::default();
        run(&mut leveler, tone(-32.0, 4000), 1.0);
        let entrance = run(&mut leveler, tone(-12.0, 300), 1.0);
        assert!(measured(&entrance[milliseconds(50)..milliseconds(100)]) < TARGET_LUFS + 5.0);
    }

    #[test]
    fn a_quiet_voice_comes_back_after_the_music() {
        let mut leveler = Leveler::default();
        run(&mut leveler, tone(-12.0, 4000), 1.0);
        let voice = run(&mut leveler, tone(-32.0, 6000), 1.0);
        assert!((end(&voice) - TARGET_LUFS).abs() < 0.5);
    }

    #[test]
    fn the_background_of_a_pause_is_not_raised() {
        let mut leveler = Leveler::default();
        run(&mut leveler, tone(-25.0, 4000), 1.0);
        let before = leveler.correction_db;
        run(&mut leveler, tone(-50.0, 5000), 1.0);
        assert!(leveler.correction_db <= before + 0.5, "{before} {}", leveler.correction_db);
    }

    #[test]
    fn turning_it_on_and_off_does_not_click_and_ends_untouched() {
        let mut leveler = Leveler::default();
        let mut sound = run(&mut leveler, tone(-32.0, 3000), 1.0);
        let off = run(&mut leveler, tone(-32.0, 1000), 0.0);
        assert_eq!(off[milliseconds(100)..], tone(-32.0, 1000)[milliseconds(100)..]);
        sound.extend(off);
        sound.extend(run(&mut leveler, tone(-32.0, 1000), 1.0));
        let limit = 1.5 * decibels_to_gain(TARGET_LUFS) * std::f32::consts::TAU / 48.0;
        assert!(sound.windows(2).all(|pair| (pair[1][0] - pair[0][0]).abs() < limit));
    }

    #[test]
    fn it_never_allocates() {
        let mut leveler = Leveler::default();
        let mut block = tone(-12.0, 100);
        assert_no_allocation(|| leveler.process(&mut block, 0.7));
    }
}
