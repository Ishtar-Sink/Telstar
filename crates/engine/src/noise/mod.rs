//! Redução de ruído da voz, com três modelos à escolha.

mod advanced;
mod light;
pub mod nvidia;

use telstar_core::SuppressionModel;

use self::{advanced::Advanced, light::Light, nvidia::Nvidia};
use crate::dsp::crossfade::Crossfade;

/// 10 ms de voz: os modelos trabalham neste passo.
pub const BLOCK: usize = 480;
pub type Voice = [f32; BLOCK];
/// O maior atraso entre os modelos, em blocos.
const MAX_DELAY: usize = Nvidia::DELAY;
const _: () = assert!(MAX_DELAY >= Advanced::DELAY && MAX_DELAY >= Light::DELAY);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Suppression {
    pub model: SuppressionModel,
    /// De 0 (quase nada) a 1 (tira tudo o que não é voz).
    pub strength: f32,
}

/// Deixa o modelo pronto antes de o microfone precisar dele.
pub fn prepare(model: SuppressionModel) {
    if model == SuppressionModel::Advanced {
        advanced::prepare();
    }
}

pub struct NoiseSuppressor {
    light: Light,
    advanced: Advanced,
    nvidia: Nvidia,
    /// As últimas entradas, da mais nova para a mais velha.
    history: [Voice; MAX_DELAY + 1],
    /// Atraso da saída atual, em blocos. Zero é a voz original.
    delay: usize,
    /// Cada modelo atrasa a voz num tanto, então trocar precisa de emenda.
    fade: Crossfade,
    /// Quanto do som original volta à voz limpa.
    residue: f32,
}

impl NoiseSuppressor {
    pub fn new() -> Self {
        Self {
            light: Light::new(),
            advanced: Advanced::new(),
            nvidia: Nvidia::default(),
            history: [[0.0; BLOCK]; MAX_DELAY + 1],
            delay: 0,
            fade: Crossfade::default(),
            residue: 0.0,
        }
    }

    /// Sem `suppression`, devolve a entrada intocada.
    pub fn process(&mut self, input: &Voice, suppression: Option<Suppression>) -> Voice {
        self.history.rotate_right(1);
        self.history[0] = *input;

        let (mut output, delay) = self.clean(input, suppression).unwrap_or((*input, 0));
        if let (Some(Suppression { strength, .. }), 1..) = (suppression, delay) {
            self.restore_residue(&mut output, delay, strength);
        }
        if delay != self.delay {
            self.delay = delay;
            self.fade.begin();
        }
        output.map(|sample| self.fade.process([sample; 2])[0])
    }

    /// Enquanto o modelo escolhido não tem voz pronta, o leve segura.
    fn clean(&mut self, input: &Voice, suppression: Option<Suppression>) -> Option<(Voice, usize)> {
        let model = suppression.map(|it| it.model);
        if model != Some(SuppressionModel::Advanced) {
            self.advanced.rest();
        }
        if model != Some(SuppressionModel::Nvidia) {
            self.nvidia.rest();
        }
        let chosen = match model {
            Some(SuppressionModel::Advanced) => {
                self.advanced.process(input).map(|voice| (voice, Advanced::DELAY))
            }
            Some(SuppressionModel::Nvidia) => {
                self.nvidia.process(input).map(|voice| (voice, Nvidia::DELAY))
            }
            Some(SuppressionModel::Light) | None => None,
        };
        if chosen.is_some() {
            self.light.rest();
            return chosen;
        }
        if model.is_none() {
            self.light.rest();
            return None;
        }
        self.light.process(input).map(|voice| (voice, Light::DELAY))
    }

    /// Mistura um resto do original, que muda aos poucos ao longo do bloco para não estalar.
    fn restore_residue(&mut self, cleaned: &mut Voice, delay: usize, strength: f32) {
        // O ouvido percebe em dB: ao quadrado, o meio do controle já tira bastante (-12 dB).
        let target = (1.0 - strength).powi(2);
        let step = (target - self.residue) / BLOCK as f32;
        for (sample, original) in cleaned.iter_mut().zip(&self.history[delay]) {
            self.residue += step;
            *sample += (original - *sample) * self.residue;
        }
        self.residue = target;
    }
}

#[cfg(test)]
pub use advanced::wait_until_ready;

#[cfg(test)]
mod tests {
    use super::*;

    const MODELS: [SuppressionModel; 2] = [SuppressionModel::Light, SuppressionModel::Advanced];

    fn run(model: SuppressionModel, strength: f32, input: &[f32]) -> Vec<f32> {
        wait_until_ready();
        let mut suppressor = NoiseSuppressor::new();
        let blocks = input.as_chunks::<BLOCK>().0.iter();
        blocks
            .flat_map(|it| suppressor.process(it, Some(Suppression { model, strength })))
            .collect()
    }

    /// Uma nota com harmônicos que entra e sai, parecida o bastante com voz para passar.
    fn vowel(index: usize) -> f32 {
        let time = index as f32 / 48_000.0;
        let pitch = 130.0 + 12.0 * (time * 9.0).sin();
        let harmonics = (1..=12).map(|n| {
            let n = n as f32;
            (std::f32::consts::TAU * pitch * n * time).sin() / n
        });
        let syllable = (std::f32::consts::PI * time * 3.0).sin().abs();
        0.1 * syllable * harmonics.sum::<f32>()
    }

    fn correlation(left: &[f32], right: &[f32]) -> f32 {
        let product = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        product(left, right) / (product(left, left) * product(right, right)).sqrt()
    }

    /// Com a força no meio, o original volta alinhado com a voz limpa; fora de hora, soaria oco.
    #[test]
    fn the_original_comes_back_in_step_with_the_clean_voice() {
        let input: Vec<f32> = (0..96_000).map(vowel).collect();
        for (model, delay) in MODELS.into_iter().zip([Light::DELAY, Advanced::DELAY]) {
            let start = 48_000;
            let score = |output: &[f32], delay: usize| {
                correlation(&output[start..], &input[start - delay..input.len() - delay])
            };
            let original = run(model, 0.0, &input);
            assert!(score(&original, delay * BLOCK) > 0.999, "{model:?}");
            let cleaned = run(model, 1.0, &input);
            let aligned = score(&cleaned, delay * BLOCK);
            let shifts = (0..=8 * BLOCK).step_by(24);
            let best = shifts.map(|shift| score(&cleaned, shift)).fold(0.0, f32::max);
            assert!(aligned > 0.3 && aligned >= best - 0.02, "{model:?}: {aligned} de {best}");
        }
    }
}
