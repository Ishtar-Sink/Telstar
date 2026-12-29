use std::{
    f32::consts::FRAC_PI_2,
    sync::{Arc, OnceLock},
    thread,
};

use realfft::{num_complex::Complex32, ComplexToReal, RealFftPlanner, RealToComplex};
use tract_onnx::{prelude::*, tract_hir::internal::anyhow};

use super::{Voice, BLOCK};

static MODEL_FILE: &[u8] = include_bytes!("../../models/dpdfnet2_48khz_hr.onnx");
const WINDOW: usize = BLOCK * 2;
const BINS: usize = BLOCK + 1;

struct Model {
    network: Arc<TypedRunnableModel>,
    /// A memória da rede antes do primeiro som.
    initial_state: Tensor,
}

static MODEL: OnceLock<Option<Model>> = OnceLock::new();

/// Abre o modelo em segundo plano, na primeira vez que alguém o escolhe. Leva uns 200 ms, tempo
/// demais para a linha do microfone.
pub fn prepare() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        thread::spawn(|| {
            let model = Model::load()
                .inspect_err(|error| tracing::error!(%error, "a redução avançada não abriu"));
            let _ = MODEL.set(model.ok());
        });
    });
}

impl Model {
    fn load() -> TractResult<Self> {
        let onnx = tract_onnx::onnx();
        let file = onnx.proto_model_for_read(&mut &*MODEL_FILE)?;
        let metadata = |key: &str| {
            let entry = file.metadata_props.iter().find(|entry| entry.key == key);
            entry.map(|entry| entry.value.as_str()).ok_or_else(|| anyhow!("falta {key} no modelo"))
        };
        let mut state: Vec<f32> = vec![0.0; metadata("state_size")?.parse()?];
        let starts = [metadata("erb_norm_init")?, metadata("spec_norm_init")?];
        let values = starts.iter().flat_map(|list| list.split(','));
        for (slot, value) in state.iter_mut().zip(values) {
            *slot = value.trim().parse()?;
        }
        let initial_state = Tensor::from_shape(&[state.len()], &state)?;
        let network = onnx.model_for_proto_model(&file)?.into_optimized()?.into_runnable()?;
        // Um passo em silêncio: um modelo que não roda falha aqui, onde fica registrado.
        let silence = Tensor::zero::<f32>(&[1, 1, BINS, 2])?;
        network.run(tvec!(silence.into(), initial_state.clone().into()))?;
        Ok(Self { network, initial_state })
    }
}

/// DPDFNet2: rede neural que limpa bem mais, em troca de processador e atraso.
///
/// A rede aloca memória a cada bloco. Isso cabe na linha do microfone, que tem folga nas filas, e
/// não aconteceria nas linhas de saída.
pub struct Advanced {
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
    window: [f32; WINDOW],
    previous: Voice,
    /// Segunda metade da janela anterior, à espera da próxima.
    tail: Voice,
    state: Option<Tensor>,
    blocks: usize,
}

impl Advanced {
    /// Uma janela inteira, mais os quadros à frente que a rede espera.
    pub const DELAY: usize = 5;

    pub fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        Self {
            forward: planner.plan_fft_forward(WINDOW),
            inverse: planner.plan_fft_inverse(WINDOW),
            window: std::array::from_fn(vorbis),
            previous: [0.0; BLOCK],
            tail: [0.0; BLOCK],
            state: None,
            blocks: 0,
        }
    }

    pub fn rest(&mut self) {
        self.state = None;
    }

    /// Nada sai enquanto o modelo abre e a primeira voz não atravessa a rede.
    pub fn process(&mut self, input: &Voice) -> Option<Voice> {
        let model = MODEL.get()?.as_ref()?;
        if self.state.is_none() {
            (self.previous, self.tail, self.blocks) = ([0.0; BLOCK], [0.0; BLOCK], 0);
        }
        let state = self.state.take().unwrap_or_else(|| model.initial_state.clone());
        let (cleaned, state) = self.run(model, input, state).ok()?;
        self.state = Some(state);
        self.previous = *input;
        self.blocks += 1;
        (self.blocks > Self::DELAY).then_some(cleaned)
    }

    fn run(&mut self, model: &Model, input: &Voice, state: Tensor) -> TractResult<(Voice, Tensor)> {
        let samples = self.previous.iter().chain(input).zip(&self.window);
        let mut time: Vec<f32> = samples.map(|(sample, weight)| sample * weight).collect();
        let mut spectrum = self.forward.make_output_vec();
        self.forward.process(&mut time, &mut spectrum)?;

        let parts: Vec<f32> = spectrum.iter().flat_map(|bin| [bin.re, bin.im]).collect();
        let parts = Tensor::from_shape(&[1, 1, BINS, 2], &parts)?;
        let mut outputs = model.network.run(tvec!(parts.into(), state.into()))?;
        let state = outputs.remove(1).into_tensor();

        let cleaned = outputs.remove(0).into_tensor();
        let cleaned = cleaned.to_plain_array_view::<f32>()?;
        let mut values = cleaned.iter().copied();
        for bin in &mut spectrum {
            *bin = Complex32::new(values.next().unwrap_or(0.0), values.next().unwrap_or(0.0));
        }
        // Som real não tem parte imaginária nas duas pontas do espectro.
        spectrum[0].im = 0.0;
        spectrum[BINS - 1].im = 0.0;
        self.inverse.process(&mut spectrum, &mut time)?;

        let weighted = |index: usize| time[index] * self.window[index] / WINDOW as f32;
        let ready = std::array::from_fn(|index| self.tail[index] + weighted(index));
        self.tail = std::array::from_fn(|index| weighted(BLOCK + index));
        Ok((ready, state))
    }
}

/// Janela em que duas metades sobrepostas somam um.
fn vorbis(index: usize) -> f32 {
    let slope = (FRAC_PI_2 * (index as f32 + 0.5) / BLOCK as f32).sin();
    (FRAC_PI_2 * slope * slope).sin()
}

#[cfg(test)]
pub fn wait_until_ready() {
    prepare();
    assert!(MODEL.wait().is_some(), "o modelo não abriu");
}
