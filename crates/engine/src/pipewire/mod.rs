//! Implementação de `AudioEngine` com PipeWire.
//!
//! Uma linha só conversa com o servidor de som e mantém tudo o que o motor abre nele. O som passa
//! em outra, de tempo real, criada pela biblioteca. Se o servidor cai, tudo é refeito do zero na
//! conexão seguinte.

mod connection;
mod microphone;
mod program;
mod registry;
mod stream;
mod supervisor;
mod virtual_device;
mod world;

use std::{
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::JoinHandle,
    time::Duration,
};

use ::pipewire::channel::{channel, Sender};
use telstar_core::{
    AudioApplication, AudioDevice, AudioEngine, Devices, EngineError, EngineStatus, Meters,
    MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue,
};

use crate::{graph::Diagnostics, shared::Shared};
use virtual_device::VirtualDevice;

/// Logo depois de iniciar, a lista ainda está a caminho.
const LISTING_LIMIT: Duration = Duration::from_secs(2);

enum Message {
    Sync,
    Stop,
}

/// Dispositivos vistos por último. `None` sem conexão com o servidor.
#[derive(Default)]
struct DeviceList {
    devices: Mutex<Option<Vec<AudioDevice>>>,
    arrived: Condvar,
}

impl DeviceList {
    fn publish(&self, devices: Option<Vec<AudioDevice>>) {
        *self.lock() = devices;
        self.arrived.notify_all();
    }

    fn wait(&self) -> Option<Vec<AudioDevice>> {
        self.arrived
            .wait_timeout_while(self.lock(), LISTING_LIMIT, |devices| devices.is_none())
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .clone()
    }

    fn lock(&self) -> MutexGuard<'_, Option<Vec<AudioDevice>>> {
        self.devices.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct PipewireEngine {
    shared: Arc<Shared>,
    devices: Arc<DeviceList>,
    messages: Sender<Message>,
    connection: Option<JoinHandle<()>>,
}

impl PipewireEngine {
    pub fn start() -> Result<Self, EngineError> {
        let shared = Arc::new(Shared::default());
        let devices = Arc::new(DeviceList::default());
        let (messages, inbox) = channel();
        let (thread_shared, thread_devices) = (shared.clone(), devices.clone());
        let connection = std::thread::Builder::new()
            .name("telstar-pipewire".into())
            .spawn(move || connection::run(&thread_shared, &thread_devices, inbox))
            .map_err(|error| EngineError(format!("Não foi possível iniciar o motor: {error}")))?;
        Ok(Self { shared, devices, messages, connection: Some(connection) })
    }

    /// Números de cada ligação.
    pub fn diagnostics(&self) -> Diagnostics {
        self.shared.diagnosis.report()
    }
}

impl AudioEngine for PipewireEngine {
    fn devices(&self) -> Result<Vec<AudioDevice>, EngineError> {
        self.devices.wait().ok_or_else(|| EngineError("O PipeWire não está respondendo.".into()))
    }

    fn own_devices(&self) -> Devices {
        VirtualDevice::by_role()
    }

    fn sync(&self, state: &MixerState) {
        if self.shared.sync(state) {
            let _ = self.messages.send(Message::Sync);
        }
    }

    fn status(&self) -> EngineStatus {
        self.shared.status()
    }

    fn applications(&self) -> Vec<AudioApplication> {
        self.shared.applications()
    }

    fn application_icon(&self, _executable: &str) -> Option<Vec<u8>> {
        None
    }

    fn meters(&self) -> Meters {
        self.shared.meters()
    }

    fn play_cue(&self, cue: MuteCue, volume: f32) {
        self.shared.play_cue(cue, volume);
    }

    fn microphone_test(&self) -> MicrophoneTestStatus {
        self.shared.microphone_test()
    }

    fn control_microphone_test(&self, action: MicrophoneTestAction) -> Result<(), EngineError> {
        self.shared.control_microphone_test(action)
    }
}

impl Drop for PipewireEngine {
    fn drop(&mut self) {
        let _ = self.messages.send(Message::Stop);
        if let Some(connection) = self.connection.take() {
            let _ = connection.join();
        }
    }
}
