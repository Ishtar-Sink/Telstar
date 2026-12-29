use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use telstar_core::{DeviceId, MixerState};

use crate::files::with_suffix;
use crate::log;
use crate::ports::SettingsSource;

/// A parte do estado do mixer que interessa ao vigia.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub manage_default_device: bool,
    pub sink: Option<DeviceId>,
    pub monitor: Option<DeviceId>,
    /// Os outros cabos do mixer: nunca servem para devolver o som.
    pub other_cables: Vec<DeviceId>,
    pub fallback_gain: f32,
}

/// Com a troca autorizada: programas tocam em `sink` e o usuário ouve em `monitor`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handover {
    pub sink: DeviceId,
    pub monitor: DeviceId,
}

impl Settings {
    pub fn handover(&self) -> Option<Handover> {
        match (&self.sink, &self.monitor) {
            (Some(sink), Some(monitor)) if self.manage_default_device && sink != monitor => {
                Some(Handover { sink: sink.clone(), monitor: monitor.clone() })
            }
            _ => None,
        }
    }
}

impl From<&MixerState> for Settings {
    fn from(state: &MixerState) -> Self {
        let devices = &state.devices;
        Self {
            manage_default_device: state.behavior.manage_default_device,
            sink: devices.sink.clone(),
            monitor: devices.monitor.clone(),
            other_cables: [&devices.stream, &devices.virtual_microphone, &devices.calls]
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            fallback_gain: state.fallback_gain(),
        }
    }
}

/// Lê `state.json`, que é do app: o vigia nunca escreve nele.
pub struct SettingsFile {
    path: PathBuf,
    last: Option<Settings>,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path, last: None }
    }

    /// Com o arquivo danificado, o último lido é mais novo que a cópia.
    fn recover(&self, error: &io::Error) -> Settings {
        if error.kind() != ErrorKind::NotFound {
            log::write(&format!("estado do mixer ilegível: {error}"));
        }
        self.last
            .clone()
            .or_else(|| read(&with_suffix(&self.path, ".bak")).ok())
            .unwrap_or_else(|| Settings::from(&MixerState::default()))
    }
}

impl SettingsSource for SettingsFile {
    fn load(&mut self) -> Settings {
        let settings = read(&self.path).unwrap_or_else(|error| self.recover(&error));
        self.last = Some(settings.clone());
        settings
    }
}

fn read(path: &Path) -> io::Result<Settings> {
    let state: MixerState = serde_json::from_slice(&fs::read(path)?)?;
    Ok(Settings::from(&state))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(sink: &str) -> String {
        format!(
            r#"{{"devices":{{"sink":"{sink}","monitor":"speakers","stream":"live","calls":"calls"}},
                "behavior":{{"manageDefaultDevice":true}}}}"#
        )
    }

    #[test]
    fn the_file_is_read_again_each_time() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("state.json");
        let mut source = SettingsFile::new(path.clone());
        assert_eq!(source.load().handover(), None);

        fs::write(&path, state("cable-a")).unwrap();
        let settings = source.load();
        assert_eq!(settings.handover().unwrap().sink, "cable-a");
        assert_eq!(settings.other_cables, ["live", "calls"]);

        fs::write(&path, state("cable-b")).unwrap();
        assert_eq!(source.load().sink.as_deref(), Some("cable-b"));
    }

    #[test]
    fn a_file_damaged_by_a_power_cut_gives_way_to_the_backup() {
        for damaged in [&[][..], &[0; 900], b"{\"devices\":{"] {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("state.json");
            fs::write(&path, damaged).unwrap();
            fs::write(folder.path().join("state.json.bak"), state("cable")).unwrap();

            assert_eq!(SettingsFile::new(path).load().sink.as_deref(), Some("cable"));
        }
    }

    #[test]
    fn a_file_damaged_while_running_keeps_the_last_settings() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("state.json");
        fs::write(&path, state("new")).unwrap();
        fs::write(folder.path().join("state.json.bak"), state("old")).unwrap();
        let mut source = SettingsFile::new(path.clone());
        source.load();

        fs::write(&path, "").unwrap();
        assert_eq!(source.load().sink.as_deref(), Some("new"));
    }

    #[test]
    fn the_same_device_on_both_ends_is_never_handed_over() {
        let mut state: MixerState = serde_json::from_str(&state("speakers")).unwrap();
        assert_eq!(Settings::from(&state).handover(), None);
        state.behavior.manage_default_device = false;
        assert_eq!(Settings::from(&state).handover(), None);
    }
}
