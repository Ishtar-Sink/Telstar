//! O que a porta `AudioEngine` e o supervisor de cada sistema dividem.

use std::sync::{Arc, Mutex, PoisonError};

use telstar_core::{
    AudioApplication, DeviceRole, EngineError, EngineStatus, Meters, MicrophoneProcessing,
    MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue, StreamHealth,
};

use crate::{
    dsp::cue::CueTrigger, graph::Diagnosis, microphone::MicrophoneSettings,
    microphone_test::MicrophoneTest, routing::Routing, status::StatusBoard,
};

pub struct Shared {
    pub routing: Arc<Routing>,
    pub status: StatusBoard,
    pub applications: Mutex<Vec<AudioApplication>>,
    pub microphone: Arc<MicrophoneSettings>,
    pub microphone_test: Arc<MicrophoneTest>,
    pub cue: Arc<CueTrigger>,
    pub diagnosis: Diagnosis,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            routing: Arc::default(),
            status: StatusBoard::default(),
            applications: Mutex::default(),
            microphone: Arc::new(MicrophoneSettings::new(&MicrophoneProcessing::default())),
            microphone_test: Arc::default(),
            cue: Arc::default(),
            diagnosis: Diagnosis::default(),
        }
    }
}

impl Shared {
    /// Devolve `true` se o supervisor precisa rever os dispositivos.
    pub fn sync(&self, state: &MixerState) -> bool {
        self.microphone.update(&state.microphone);
        self.routing.apply(state)
    }

    pub fn status(&self) -> EngineStatus {
        self.status.report()
    }

    pub fn applications(&self) -> Vec<AudioApplication> {
        self.applications.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn publish_applications(&self, applications: Vec<AudioApplication>) {
        *self.applications.lock().unwrap_or_else(PoisonError::into_inner) = applications;
    }

    pub fn meters(&self) -> Meters {
        self.routing.take_meters()
    }

    pub fn play_cue(&self, cue: MuteCue, volume: f32) {
        self.cue.play(cue, volume);
    }

    pub fn microphone_test(&self) -> MicrophoneTestStatus {
        self.microphone_test.status()
    }

    pub fn control_microphone_test(&self, action: MicrophoneTestAction) -> Result<(), EngineError> {
        let is_running = self.status().streams.iter().any(|stream| {
            stream.role == DeviceRole::Microphone && stream.health == StreamHealth::Running
        });
        // Parar vale sempre: fechar a tela não pode dar erro.
        if !is_running && action != MicrophoneTestAction::Stop {
            return Err(EngineError("O microfone selecionado não está ativo.".into()));
        }
        self.microphone_test.control(action);
        Ok(())
    }
}
