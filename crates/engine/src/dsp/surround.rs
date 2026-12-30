//! Som de um programa em até 7.1, convertido para estéreo.
//!
//! Há dois caminhos. A mistura simples serve a caixas e à Live. O outro é só para fones: cada
//! canal passa pelo filtro que imita como o som de um alto-falante naquela direção chega às duas
//! orelhas. A origem dos filtros está em `assets/README.md`.

use std::{f32::consts::FRAC_1_SQRT_2, sync::LazyLock};

use crate::frame::{milliseconds, Frame, SILENCE};

pub const CHANNELS: usize = 8;
/// Na ordem do Windows: frontais, centro, graves, traseiros e laterais.
pub type SurroundFrame = [f32; CHANNELS];

const TAPS: usize = 192;
const LFE: usize = 3;
const LFE_GAIN: f32 = 0.5;
/// Abaixo disto, um canal conta como vazio.
const PRESENCE: f32 = 1e-5;
const FADE_STEP: f32 = 1.0 / milliseconds(20) as f32;

type Filter = [f32; TAPS];

/// Filtros de um par de alto-falantes: orelha do mesmo lado e orelha oposta.
struct Pair {
    near: Filter,
    far: Filter,
}

/// Centro, frontais, laterais e traseiros.
static PAIRS: LazyLock<[Pair; 4]> = LazyLock::new(|| {
    let data = include_bytes!("../../assets/surround-hrir.f32");
    let samples = data.as_chunks::<4>().0;
    // De trás para a frente, para a convolução virar um produto direto com o histórico.
    let filter = |index: usize| -> Filter {
        std::array::from_fn(|tap| f32::from_le_bytes(samples[(index + 1) * TAPS - 1 - tap]))
    };
    std::array::from_fn(|pair| Pair { near: filter(pair * 2), far: filter(pair * 2 + 1) })
});

/// Um alto-falante: canal, par de filtros e se fica à direita.
const SPEAKERS: [(usize, usize, bool); 7] = [
    (0, 1, false),
    (1, 1, true),
    (2, 0, false),
    (4, 3, false),
    (5, 3, true),
    (6, 2, false),
    (7, 2, true),
];

/// Mistura comum: o som só estéreo passa intacto.
pub fn downmix(frame: &SurroundFrame) -> Frame {
    let [left, right, center, lfe, back_left, back_right, side_left, side_right] = *frame;
    let shared = center * FRAC_1_SQRT_2 + lfe * LFE_GAIN;
    [
        left + shared + (back_left + side_left) * FRAC_1_SQRT_2,
        right + shared + (back_right + side_right) * FRAC_1_SQRT_2,
    ]
}

/// Converte os pacotes de um programa.
pub struct SurroundRenderer {
    headphones: Headphones,
    /// O programa já tocou algo além do estéreo. Não volta atrás: o timbre mudaria no meio do jogo.
    is_surround: bool,
    /// Quanto do som vem do caminho dos fones, de 0 a 1.
    presence: f32,
}

impl Default for SurroundRenderer {
    fn default() -> Self {
        Self { headphones: Headphones::new(&PAIRS), is_surround: false, presence: 0.0 }
    }
}

impl SurroundRenderer {
    /// Preenche `mixed` com a mistura comum e `heard` com o que o usuário ouve. Os três trechos têm
    /// o mesmo tamanho.
    pub fn process(
        &mut self,
        packet: &[SurroundFrame],
        for_headphones: bool,
        mixed: &mut [Frame],
        heard: &mut [Frame],
    ) {
        for (output, frame) in mixed.iter_mut().zip(packet) {
            *output = downmix(frame);
        }
        heard.copy_from_slice(mixed);
        self.is_surround = self.is_surround
            || packet.iter().any(|frame| frame[2..].iter().any(|it| it.abs() > PRESENCE));
        let target = f32::from(for_headphones && self.is_surround);
        if target == 0.0 && self.presence == 0.0 {
            return;
        }
        if self.presence == 0.0 {
            self.headphones.clear();
        }
        for (output, frame) in heard.iter_mut().zip(packet) {
            let around = self.headphones.process(frame);
            self.presence += (target - self.presence).clamp(-FADE_STEP, FADE_STEP);
            *output = [0, 1].map(|ear| output[ear] + (around[ear] - output[ear]) * self.presence);
        }
    }
}

struct Headphones {
    pairs: &'static [Pair; 4],
    /// Cada amostra é escrita duas vezes, então os últimos `TAPS` valores são sempre contíguos.
    history: [[f32; TAPS * 2]; SPEAKERS.len()],
    position: usize,
}

impl Headphones {
    fn new(pairs: &'static [Pair; 4]) -> Self {
        Self { pairs, history: [[0.0; TAPS * 2]; SPEAKERS.len()], position: 0 }
    }

    fn clear(&mut self) {
        self.history.iter_mut().for_each(|history| history.fill(0.0));
    }

    fn process(&mut self, frame: &SurroundFrame) -> Frame {
        let position = self.position;
        self.position = (position + 1) % TAPS;
        let mut ears = SILENCE;
        for (history, (channel, pair, is_right)) in self.history.iter_mut().zip(SPEAKERS) {
            history[position] = frame[channel];
            history[position + TAPS] = frame[channel];
            let recent = &history[position + 1..=position + TAPS];
            let pair = &self.pairs[pair];
            let near = usize::from(is_right);
            ears[near] += convolve(recent, &pair.near);
            ears[1 - near] += convolve(recent, &pair.far);
        }
        // Grave profundo não tem direção.
        ears.map(|ear| ear + frame[LFE] * LFE_GAIN)
    }
}

/// Soma em oito colunas, que o compilador transforma em instruções vetoriais.
fn convolve(samples: &[f32], filter: &Filter) -> f32 {
    let mut lanes = [0f32; 8];
    for (samples, taps) in samples.as_chunks::<8>().0.iter().zip(filter.as_chunks::<8>().0) {
        for lane in 0..8 {
            lanes[lane] += samples[lane] * taps[lane];
        }
    }
    lanes.iter().sum()
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::{allocation_guard::assert_no_allocation, frame::SAMPLE_RATE};

    const PACKET: usize = 480;

    fn tone(channel: usize, frequency: f32, length: usize) -> Vec<SurroundFrame> {
        let step = TAU * frequency / SAMPLE_RATE as f32;
        (0..length)
            .map(|index| {
                let mut frame = [0.0; CHANNELS];
                frame[channel] = 0.5 * (step * index as f32).sin();
                frame
            })
            .collect()
    }

    fn render(renderer: &mut SurroundRenderer, input: &[SurroundFrame], on: bool) -> Vec<Frame> {
        let mut output = Vec::new();
        for packet in input.chunks(PACKET) {
            let mut mixed = vec![SILENCE; packet.len()];
            let mut heard = mixed.clone();
            renderer.process(packet, on, &mut mixed, &mut heard);
            output.extend(heard);
        }
        output
    }

    /// Energia média em cada orelha depois do aquecimento.
    fn energy(frames: &[Frame]) -> [f32; 2] {
        let settled = &frames[frames.len() / 2..];
        [0, 1].map(|ear| {
            settled.iter().map(|it| it[ear] * it[ear]).sum::<f32>() / settled.len() as f32
        })
    }

    #[test]
    fn stereo_programs_pass_untouched_even_on_headphones() {
        let mut input = tone(0, 440.0, PACKET * 10);
        input.iter_mut().for_each(|frame| frame[1] = -0.3 * frame[0]);
        let output = render(&mut SurroundRenderer::default(), &input, true);
        assert!(output.iter().zip(&input).all(|(out, frame)| out[..] == frame[..2]));
    }

    #[test]
    fn speakers_get_every_channel_on_its_side() {
        for (channel, expected) in [(2, [0.25, 0.25]), (4, [0.5, 0.0]), (7, [0.0, 0.5])] {
            let input = tone(channel, 440.0, PACKET * 10);
            let output = render(&mut SurroundRenderer::default(), &input, false);
            // 0,5 de pico tem energia 0,125; aqui, relativa a ela.
            for (ear, share) in energy(&output).into_iter().zip(expected) {
                let share = if channel == 2 { share * 2.0 } else { share };
                assert!((ear / 0.125 - share).abs() < 0.01, "canal {channel}: {ear}");
            }
        }
    }

    #[test]
    fn on_headphones_a_side_reaches_the_near_ear_louder_and_mirrored() {
        let side = |channel| {
            energy(&render(&mut SurroundRenderer::default(), &tone(channel, 1500.0, 9600), true))
        };
        let (left, right) = (side(6), side(7));
        assert!(left[0] > left[1] * 3.0, "{left:?}");
        assert!((left[0] - right[1]).abs() < 1e-4 && (left[1] - right[0]).abs() < 1e-4);
        let front = side(2);
        assert!((front[0] - front[1]).abs() < 1e-6);
    }

    #[test]
    fn headphones_keep_the_bass_and_the_overall_level() {
        for frequency in [60.0, 150.0, 1000.0] {
            let input = tone(4, frequency, 19_200);
            let mixed = energy(&render(&mut SurroundRenderer::default(), &input, false));
            let heard = energy(&render(&mut SurroundRenderer::default(), &input, true));
            let change = 10.0 * ((heard[0] + heard[1]) / (mixed[0] + mixed[1])).log10();
            assert!(change.abs() < 5.0, "{frequency} Hz mudou {change} dB");
        }
    }

    #[test]
    fn changing_the_output_ramps_instead_of_jumping() {
        let mut renderer = SurroundRenderer::default();
        let input = tone(6, 100.0, PACKET * 40);
        let mut output = render(&mut renderer, &input[..PACKET * 20], true);
        output.extend(render(&mut renderer, &input[PACKET * 20..], false));
        let jump = output.windows(2).map(|it| (it[1][0] - it[0][0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.02, "{jump}");
        assert_eq!(renderer.presence, 0.0);
    }

    #[test]
    fn rendering_never_allocates() {
        let mut renderer = SurroundRenderer::default();
        let input = tone(5, 440.0, PACKET);
        let (mut mixed, mut heard) = ([SILENCE; PACKET], [SILENCE; PACKET]);
        assert_no_allocation(|| {
            for round in 0..20 {
                renderer.process(&input, round < 10, &mut mixed, &mut heard);
            }
        });
    }
}
