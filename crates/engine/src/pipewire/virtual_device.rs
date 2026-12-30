//! Os dispositivos que o próprio Telstar cria, no lugar dos cabos virtuais do Windows.
//!
//! A entrada dos programas sobrevive ao motor: se ele cai, os programas ficam em silêncio até o vigia
//! baixar o volume da saída física e trocar a saída padrão. Os outros somem com o motor.

use std::time::Instant;

use ::pipewire::{core::CoreRc, node::Node, properties::properties, registry::RegistryRc};
use telstar_core::{AudioDevice, DeviceDirection, DeviceRole, Devices};

use super::world::ObjectId;
use crate::backoff::Backoff;

const OWN_PREFIX: &str = "telstar.";

/// O nó é do Telstar, seja dispositivo ou fluxo.
pub fn is_own(node_name: &str) -> bool {
    node_name.starts_with(OWN_PREFIX)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualDevice {
    /// Onde os programas tocam.
    Sink,
    /// A mixagem da transmissão, que o OBS grava.
    Live,
    /// A voz tratada, que os programas de conversa gravam.
    Microphone,
    /// Onde toca o que deve ficar separado como chamada.
    Calls,
}

impl VirtualDevice {
    const ALL: [Self; 4] = [Self::Sink, Self::Live, Self::Microphone, Self::Calls];

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|device| device.id() == id)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Sink => "telstar.sink",
            Self::Live => "telstar.live",
            Self::Microphone => "telstar.microphone",
            Self::Calls => "telstar.calls",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Sink => "Telstar",
            Self::Live => "Telstar Live",
            Self::Microphone => "Telstar Microfone",
            Self::Calls => "Telstar Chamadas",
        }
    }

    pub fn role(self) -> DeviceRole {
        match self {
            Self::Sink => DeviceRole::Sink,
            Self::Live => DeviceRole::Stream,
            Self::Microphone => DeviceRole::VirtualMicrophone,
            Self::Calls => DeviceRole::Calls,
        }
    }

    /// Como os outros programas o enxergam: uma saída para tocar ou uma entrada para gravar.
    pub fn media_class(self) -> &'static str {
        match self {
            Self::Sink | Self::Calls => "Audio/Sink",
            Self::Live | Self::Microphone => "Audio/Source",
        }
    }

    /// Fora as chamadas: aqui todo programa pode ser capturado, e uma entrada só delas é opcional.
    pub fn by_role() -> Devices {
        let id = |device: Self| Some(device.id().into());
        Devices {
            sink: id(Self::Sink),
            stream: id(Self::Live),
            virtual_microphone: id(Self::Microphone),
            ..Devices::default()
        }
    }

    /// Todos constam como saída, porque é o Telstar quem toca ou recebe neles. Aparecem mesmo antes
    /// de existir: ganhar uma função é o que os cria.
    pub fn list() -> impl Iterator<Item = AudioDevice> {
        Self::ALL.into_iter().map(|device| AudioDevice {
            id: device.id().into(),
            name: device.name().into(),
            direction: DeviceDirection::Output,
            headphones: false,
            channels: 2,
        })
    }
}

/// A entrada dos programas. O som não sai dela: cada programa é capturado no próprio nó.
#[derive(Default)]
pub struct ProgramSink {
    node: Option<Node>,
    backoff: Backoff,
}

impl ProgramSink {
    pub fn maintain(&mut self, core: &CoreRc, exists: bool, now: Instant) {
        if exists {
            self.backoff.reset();
        } else if self.backoff.is_ready(now) {
            self.backoff.record_failure(now);
            self.node = create(core);
        }
    }

    /// `existing` pode ter sido criado por um motor anterior.
    pub fn remove(&mut self, registry: &RegistryRc, existing: Option<ObjectId>) {
        *self = Self::default();
        if let Some(id) = existing {
            let _ = registry.destroy_global(id);
        }
    }
}

fn create(core: &CoreRc) -> Option<Node> {
    let device = VirtualDevice::Sink;
    let created = core.create_object::<Node>(
        "adapter",
        &properties! {
            "factory.name" => "support.null-audio-sink",
            "node.name" => device.id(),
            "node.description" => device.name(),
            "media.class" => device.media_class(),
            "audio.position" => "FL,FR",
            "node.virtual" => "true",
            // Sem isto, uma queda do motor soltaria os programas nas caixas a todo volume.
            "object.linger" => "true",
        },
    );
    created.inspect_err(|error| tracing::warn!(%error, "entrada virtual não criada")).ok()
}
