#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use telstar_core::{
    AudioApplication, AudioDevice, AudioEngine, DeviceDirection, DeviceRole, Devices, EngineError,
    EngineStatus, Meters, MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue,
    StreamHealth, StreamStatus,
};
use telstar_service::{MixerService, StateStore};
use tempfile::TempDir;

#[derive(Default)]
pub struct FakeEngine {
    pub synced: Mutex<Vec<MixerState>>,
    pub cues: Mutex<Vec<(MuteCue, f32)>>,
    pub running: Mutex<Vec<DeviceRole>>,
    pub devices_fail: Mutex<bool>,
    pub own_devices: Devices,
}

impl AudioEngine for FakeEngine {
    fn devices(&self) -> Result<Vec<AudioDevice>, EngineError> {
        if *self.devices_fail.lock().unwrap() {
            return Err(EngineError("sem acesso ao áudio".into()));
        }
        Ok(vec![AudioDevice {
            id: "speakers".into(),
            name: "Caixas".into(),
            direction: DeviceDirection::Output,
            headphones: false,
            channels: 2,
        }])
    }

    fn own_devices(&self) -> Devices {
        self.own_devices.clone()
    }

    fn sync(&self, state: &MixerState) {
        self.synced.lock().unwrap().push(state.clone());
    }

    fn status(&self) -> EngineStatus {
        let running = self.running.lock().unwrap();
        EngineStatus {
            streams: running
                .iter()
                .map(|&role| StreamStatus { role, health: StreamHealth::Running, detail: None })
                .collect(),
            ..Default::default()
        }
    }

    fn applications(&self) -> Vec<AudioApplication> {
        vec![AudioApplication {
            executable: "discord.exe".into(),
            display_name: "Discord".into(),
            active: true,
        }]
    }

    fn application_icon(&self, _executable: &str) -> Option<Vec<u8>> {
        None
    }

    fn meters(&self) -> Meters {
        Meters::default()
    }

    fn play_cue(&self, cue: MuteCue, volume: f32) {
        self.cues.lock().unwrap().push((cue, volume));
    }

    fn microphone_test(&self) -> MicrophoneTestStatus {
        MicrophoneTestStatus::default()
    }

    fn control_microphone_test(&self, _action: MicrophoneTestAction) -> Result<(), EngineError> {
        Ok(())
    }
}

pub struct Fixture {
    pub engine: Arc<FakeEngine>,
    pub service: Arc<MixerService>,
    pub folder: TempDir,
}

impl Fixture {
    pub fn new() -> Self {
        let engine = Arc::new(FakeEngine::default());
        let folder = tempfile::tempdir().unwrap();
        let service = MixerService::new(engine.clone(), store_in(&folder));
        Self { engine, service, folder }
    }

    pub fn store(&self) -> StateStore {
        store_in(&self.folder)
    }
}

pub fn store_in(folder: &TempDir) -> StateStore {
    StateStore::new(folder.path().join("state.json"))
}
