//! Domínio do Telstar. Regras puras: nada aqui conhece Windows, HTTP ou interface.

pub mod command;
pub mod engine;
pub mod equalizer;
mod equalizer_presets;
pub mod level;
mod microphone_test;
pub mod state;

pub use command::{Command, CommandError, LevelFeedback, MixSelection};
pub use engine::{
    AudioApplication, AudioDevice, AudioEngine, DeviceDirection, EngineError, EngineStatus,
    LevelPeak, Meters, MuteCue, OptionalFilter, StreamHealth, StreamStatus,
};
pub use equalizer::{
    Bands, Equalizer, EqualizerPreset, PresetGroup, PresetId, BAND_COUNT, BAND_FREQUENCIES,
    MAX_BAND_DB,
};
pub use equalizer_presets::built_in_presets;
pub use level::{Level, MixLevels};
pub use microphone_test::{MicrophoneTestAction, MicrophoneTestPhase, MicrophoneTestStatus};
pub use state::{
    Behavior, Channel, ChannelId, ChannelKind, DeviceId, DeviceRole, Devices, MicrophoneProcessing,
    Mix, MixerState, OverlayPosition, OverlaySettings, SuppressionModel, CALLS, MASTER,
    SYSTEM_SOUNDS,
};
