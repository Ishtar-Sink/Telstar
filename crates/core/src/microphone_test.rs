use serde::{Deserialize, Serialize};

/// Pedido ao teste do microfone: gravar um trecho e ouvi-lo em repetição.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum MicrophoneTestAction {
    /// Grava por cima do trecho anterior e, ao terminar, toca o resultado tratado.
    Record,
    /// Toca a gravação. Com ela já tocando, só troca entre a tratada e a original.
    Play {
        treated: bool,
    },
    Stop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MicrophoneTestPhase {
    #[default]
    Idle,
    Recording,
    Playing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MicrophoneTestStatus {
    pub phase: MicrophoneTestPhase,
    pub treated: bool,
    pub has_recording: bool,
    /// Quanto já foi gravado ou tocado, de 0 a 1.
    pub progress: f32,
    /// Pico da voz desde a última leitura, linear, como o gate a vê: depois da redução de ruído.
    pub voice_level: f32,
    /// A voz está passando pelo gate.
    pub is_open: bool,
}
