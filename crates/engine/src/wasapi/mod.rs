//! Implementação de `AudioEngine` com WASAPI.

mod capture;
mod devices;
mod error;
mod format;
mod graph;
mod hidden_session;
mod icon;
mod listeners;
mod managed_stream;
mod process;
mod render;
mod sessions;
mod supervisor;
mod worker;

use std::{
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex, PoisonError,
    },
    thread::JoinHandle,
};

use telstar_core::{
    AudioApplication, AudioDevice, AudioEngine, DeviceRole, EngineError, EngineStatus, Meters,
    MicrophoneProcessing, MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue,
    StreamHealth,
};

pub use self::graph::{Diagnostics, LinkDiagnostics};
use self::{graph::Graph, supervisor::Supervisor};
use crate::{
    dsp::cue::CueTrigger, microphone::MicrophoneSettings, microphone_test::MicrophoneTest,
    routing::Routing, status::StatusBoard,
};

/// O que a porta pública e o supervisor dividem.
struct Shared {
    routing: Arc<Routing>,
    status: StatusBoard,
    applications: Mutex<Vec<AudioApplication>>,
    microphone: Arc<MicrophoneSettings>,
    microphone_test: Arc<MicrophoneTest>,
    cue: Arc<CueTrigger>,
    diagnosis: graph::Diagnosis,
}

pub struct WasapiEngine {
    shared: Arc<Shared>,
    /// `None` só durante o encerramento: soltar o canal é o que manda o supervisor parar.
    wake: Option<Sender<()>>,
    supervisor: Option<JoinHandle<()>>,
}

impl WasapiEngine {
    pub fn start() -> Result<Self, EngineError> {
        let shared = Arc::new(Shared {
            routing: Arc::default(),
            status: StatusBoard::default(),
            applications: Mutex::default(),
            microphone: Arc::new(MicrophoneSettings::new(&MicrophoneProcessing::default())),
            microphone_test: Arc::default(),
            cue: Arc::default(),
            diagnosis: graph::Diagnosis::default(),
        });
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
        self.shared.microphone.update(&state.microphone);
        if self.shared.routing.apply(state) {
            if let Some(wake) = &self.wake {
                let _ = wake.send(());
            }
        }
    }

    fn status(&self) -> EngineStatus {
        self.shared.status.report()
    }

    fn applications(&self) -> Vec<AudioApplication> {
        self.shared.applications.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn application_icon(&self, executable: &str) -> Option<Vec<u8>> {
        process::image_path_of(executable).and_then(|path| icon::read(&path))
    }

    fn meters(&self) -> Meters {
        self.shared.routing.take_meters()
    }

    fn play_cue(&self, cue: MuteCue, volume: f32) {
        self.shared.cue.play(cue, volume);
    }

    fn microphone_test(&self) -> MicrophoneTestStatus {
        self.shared.microphone_test.status()
    }

    fn control_microphone_test(&self, action: MicrophoneTestAction) -> Result<(), EngineError> {
        let is_running = self.status().streams.iter().any(|stream| {
            stream.role == DeviceRole::Microphone && stream.health == StreamHealth::Running
        });
        // Parar vale sempre: fechar a tela não pode dar erro.
        if !is_running && action != MicrophoneTestAction::Stop {
            return Err(EngineError("O microfone selecionado não está ativo.".into()));
        }
        self.shared.microphone_test.control(action);
        Ok(())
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
