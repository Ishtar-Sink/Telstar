use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use telstar_core::DeviceId;

use crate::files::write_atomically;
use crate::log;
use crate::ports::{PortError, PortResult, RecordStore};

/// O que o vigia mudou no Windows e ainda precisa desfazer. Sobrevive a uma queda dele ou de
/// energia.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Record {
    /// Volumes baixados que ainda não foram devolvidos.
    pub volumes: Vec<SavedVolume>,
    /// Cabos que o vigia tornou saída padrão. É mais de um só durante a troca de cabo.
    pub held_cables: Vec<DeviceId>,
    /// Saída padrão antes do cabo.
    pub previous_default: Option<DeviceId>,
    /// Saída que recebeu o som na última devolução.
    pub fallback: Option<DeviceId>,
    /// Cabo já entregue desde que a troca foi autorizada. Daí em diante, outra saída é escolha do
    /// usuário.
    pub accepted_sink: Option<DeviceId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedVolume {
    pub device: DeviceId,
    pub original: f32,
    /// Todos os níveis que o vigia já aplicou desde então. Depois de uma queda, o dispositivo
    /// pode estar em qualquer um deles; outro valor é escolha do usuário.
    pub applied: Vec<f32>,
}

impl SavedVolume {
    pub fn is_ours(&self, current: f32, tolerance: f32) -> bool {
        self.applied.iter().any(|applied| (applied - current).abs() <= tolerance)
    }
}

pub struct RecordFile {
    path: PathBuf,
}

impl RecordFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl RecordStore for RecordFile {
    fn load(&self) -> Record {
        let content = match fs::read(&self.path) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => return Record::default(),
            Err(error) => {
                log::write(&format!("registro do vigia não abre: {error}"));
                return Record::default();
            }
        };
        serde_json::from_slice(&content).unwrap_or_else(|error| {
            log::write(&format!("registro do vigia corrompido: {error}"));
            Record::default()
        })
    }

    fn save(&self, record: &Record) -> PortResult<()> {
        let result = if *record == Record::default() {
            fs::remove_file(&self.path).or_else(|error| match error.kind() {
                ErrorKind::NotFound => Ok(()),
                _ => Err(error),
            })
        } else {
            serde_json::to_vec_pretty(record)
                .map_err(Into::into)
                .and_then(|content| write_atomically(&self.path, &content))
        };
        result.map_err(|error| PortError(format!("registro do vigia não grava: {error}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> Record {
        Record {
            volumes: vec![SavedVolume {
                device: "speakers".into(),
                original: -6.0,
                applied: vec![-24.0],
            }],
            held_cables: vec!["cable".into()],
            ..Record::default()
        }
    }

    #[test]
    fn a_record_survives_and_an_empty_one_removes_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("new").join("guardian.json");
        let file = RecordFile::new(path.clone());
        assert_eq!(file.load(), Record::default());

        file.save(&record()).unwrap();
        assert_eq!(file.load(), record());

        file.save(&Record::default()).unwrap();
        file.save(&Record::default()).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn a_file_damaged_by_a_power_cut_is_ignored() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("guardian.json");
        for damaged in [&[][..], &[0; 200], b"{\"volumes\":[{"] {
            fs::write(&path, damaged).unwrap();
            assert_eq!(RecordFile::new(path.clone()).load(), Record::default());
        }
    }
}
