//! Implementação de `AudioEngine` com WASAPI.

mod capture;
mod devices;
mod error;
mod format;
mod hidden_session;
mod icon;
mod listeners;
mod process;
mod render;
mod sessions;
mod supervisor;
mod worker;

use std::{
    sync::{
        mpsc::{self, Sender},
        Arc,
    },
    thread::JoinHandle,
};

use telstar_core::{
    AudioApplication, AudioDevice, AudioEngine, EngineError, EngineStatus, Meters,
    MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue,
};

use self::supervisor::Supervisor;
use crate::{
    graph::{Diagnostics, Graph},
    shared::Shared,
};

pub struct WasapiEngine {
    shared: Arc<Shared>,
    /// `None` só durante o encerramento: soltar o canal é o que manda o supervisor parar.
    wake: Option<Sender<()>>,
    supervisor: Option<JoinHandle<()>>,
}

impl WasapiEngine {
    pub fn start() -> Result<Self, EngineError> {
        let shared = Arc::new(Shared::default());
        let (wake, wakes) = mpsc::channel();
        let supervised = shared.clone();
        let supervisor = std::thread::Builder::new()
            .name("telstar-supervisor".into())
            .spawn(move || {
                let graph = Graph::new(&supervised);
                Supervisor::new(supervised, graph).run(&wakes);
            })
            .map_err(|error| EngineError(format!("Não foi possível iniciar o motor: {error}")))?;
        Ok(Self { shared, wake: Some(wake), supervisor: Some(supervisor) })
    }

    /// Números de cada ligação e de cada saída.
    pub fn diagnostics(&self) -> Diagnostics {
        self.shared.diagnosis.report()
    }
}

impl AudioEngine for WasapiEngine {
    fn devices(&self) -> Result<Vec<AudioDevice>, EngineError> {
        devices::list()
    }

    fn sync(&self, state: &MixerState) {
        if self.shared.sync(state) {
            if let Some(wake) = &self.wake {
                let _ = wake.send(());
            }
        }
    }

    fn status(&self) -> EngineStatus {
        self.shared.status()
    }

    fn applications(&self) -> Vec<AudioApplication> {
        self.shared.applications()
    }

    fn application_icon(&self, executable: &str) -> Option<Vec<u8>> {
        process::image_path_of(executable).and_then(|path| icon::read(&path))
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

impl Drop for WasapiEngine {
    fn drop(&mut self) {
        self.wake.take();
        if let Some(supervisor) = self.supervisor.take() {
            let _ = supervisor.join();
        }
    }
}
