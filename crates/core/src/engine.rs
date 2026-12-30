use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    ChannelId, DeviceId, DeviceRole, Devices, MicrophoneTestAction, MicrophoneTestStatus,
    MixerState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceDirection {
    Output,
    Input,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    pub id: DeviceId,
    pub name: String,
    pub direction: DeviceDirection,
    /// O sistema a informa como fone ou headset.
    #[serde(default)]
    pub headphones: bool,
    /// Canais do formato configurado no sistema; 0 se ele não informa.
    #[serde(default)]
    pub channels: u16,
}

/// Programa com sessão de áudio no cabo de entrada.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioApplication {
    /// Nome do executável em minúsculas, a chave de `MixerState::routes`.
    pub executable: String,
    pub display_name: String,
    /// Há som tocando agora.
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StreamHealth {
    /// Nenhum dispositivo escolhido para o papel.
    Unassigned,
    Running,
    /// Dispositivo ausente ou com erro; o motor segue tentando.
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamStatus {
    pub role: DeviceRole,
    pub health: StreamHealth,
    pub detail: Option<String>,
}

/// Situação de um filtro que o usuário instala à parte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OptionalFilter {
    #[default]
    Missing,
    Installed,
    /// Está instalado, mas não abriu neste computador.
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub streams: Vec<StreamStatus>,
    #[serde(default)]
    pub nvidia_filter: OptionalFilter,
}

impl EngineStatus {
    /// O que os programas tocam no cabo chega aos ouvidos do usuário.
    /// Só com isso verdadeiro o vigia pode entregar a saída padrão ao cabo.
    pub fn is_audible(&self) -> bool {
        [DeviceRole::Sink, DeviceRole::Monitor].iter().all(|role| {
            self.streams
                .iter()
                .any(|stream| stream.role == *role && stream.health == StreamHealth::Running)
        })
    }
}

/// Pico recente em cada mixagem, linear, depois do ganho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelPeak {
    pub monitor: f32,
    pub stream: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meters {
    pub master: LevelPeak,
    /// Depois do volume do canal e antes do geral.
    pub channels: BTreeMap<ChannelId, LevelPeak>,
    /// Pico de cada programa depois do volume dele e antes do canal, pela chave das rotas.
    pub applications: BTreeMap<String, f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MuteCue {
    Muted,
    Unmuted,
}

#[derive(Debug, Error)]
#[error("{0}")]
pub struct EngineError(pub String);

/// Porta do motor de áudio. O serviço depende dela, nunca do WASAPI.
pub trait AudioEngine: Send + Sync {
    fn devices(&self) -> Result<Vec<AudioDevice>, EngineError>;

    /// Os dispositivos virtuais que o próprio motor cria, cada um na função para a qual existe.
    /// Vazio onde eles vêm de cabos instalados pelo usuário.
    fn own_devices(&self) -> Devices {
        Devices::default()
    }

    /// Leva o motor ao estado pedido. Retorna logo: abrir e fechar fluxos acontece em segundo plano.
    fn sync(&self, state: &MixerState);

    fn status(&self) -> EngineStatus;

    fn applications(&self) -> Vec<AudioApplication>;

    /// Ícone do programa, em PNG. `None` se ele está fechado ou não tem ícone.
    fn application_icon(&self, executable: &str) -> Option<Vec<u8>>;

    fn meters(&self) -> Meters;

    /// Toca o som de mudo só na mixagem do usuário; `volume` de 0 a 1.
    fn play_cue(&self, cue: MuteCue, volume: f32);

    /// O teste não faz parte do estado do mixer: nada dele é gravado em disco.
    fn microphone_test(&self) -> MicrophoneTestStatus;

    /// Falha se não há microfone funcionando.
    fn control_microphone_test(&self, action: MicrophoneTestAction) -> Result<(), EngineError>;
}
