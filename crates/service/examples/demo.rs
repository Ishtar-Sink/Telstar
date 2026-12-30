//! Sobe a API sem motor de áudio, para experimentar o plugin e a interface. Nada muda no som do PC.

use std::sync::Arc;

use telstar_core::{
    AudioApplication, AudioDevice, AudioEngine, DeviceDirection, EngineError, EngineStatus, Meters,
    MicrophoneTestAction, MicrophoneTestStatus, MixerState, MuteCue,
};
use telstar_service::{api, MixerService, ServiceEvent, StateStore};

struct SilentEngine;

impl AudioEngine for SilentEngine {
    fn devices(&self) -> Result<Vec<AudioDevice>, EngineError> {
        use DeviceDirection::{Input, Output};
        let devices = [
            ("speakers", "Alto-falantes (Logitech G560)", Output),
            ("headset", "Fone (Corsair)", Output),
            ("fifine", "Microfone (fifine Microphone)", Input),
            ("headset-mic", "Microfone (Corsair)", Input),
        ];
        Ok(devices
            .map(|(id, name, direction)| AudioDevice {
                id: id.into(),
                name: name.into(),
                direction,
                headphones: id == "headset",
                channels: 2,
            })
            .into())
    }

    fn sync(&self, _state: &MixerState) {}

    fn status(&self) -> EngineStatus {
        EngineStatus::default()
    }

    fn applications(&self) -> Vec<AudioApplication> {
        Vec::new()
    }

    fn application_icon(&self, _executable: &str) -> Option<Vec<u8>> {
        None
    }

    fn meters(&self) -> Meters {
        Meters::default()
    }

    fn play_cue(&self, cue: MuteCue, _volume: f32) {
        println!("som de mudo: {cue:?}");
    }

    fn microphone_test(&self) -> MicrophoneTestStatus {
        MicrophoneTestStatus::default()
    }

    fn control_microphone_test(&self, _action: MicrophoneTestAction) -> Result<(), EngineError> {
        Ok(())
    }
}

fn main() -> std::io::Result<()> {
    let store = StateStore::new(std::env::temp_dir().join("telstar-demo").join("state.json"));
    let service = MixerService::new(Arc::new(SilentEngine), store);
    let events = service.subscribe();
    let server = api::serve(service, api::default_address())?;
    println!("demonstração em http://{}", server.address());

    for event in events {
        if let ServiceEvent::LevelFeedback(level) = event {
            println!(
                "{} {:.0}% mudo={} {:?}",
                level.label,
                level.volume * 100.0,
                level.muted,
                level.mixes
            );
        }
    }
    Ok(())
}
