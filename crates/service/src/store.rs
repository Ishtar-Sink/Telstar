use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use telstar_core::MixerState;

/// Arquivo do estado, resistente a queda de energia: `state.json` é trocado inteiro ou não muda,
/// e a versão boa anterior fica em `state.json.bak`.
#[derive(Clone, Debug)]
pub struct StateStore {
    path: PathBuf,
}

impl StateStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Sempre devolve um estado utilizável: o gravado, a cópia anterior ou o padrão.
    pub fn load(&self) -> MixerState {
        if let Some(state) = self.load_current() {
            return state;
        }
        match read_state(&self.backup_path()) {
            Ok(state) => {
                tracing::warn!("estado recuperado da cópia anterior");
                state
            }
            Err(error) if error.kind() == ErrorKind::NotFound => MixerState::default(),
            Err(error) => {
                tracing::error!(%error, "a cópia do estado também não abre; usando o padrão");
                MixerState::default()
            }
        }
    }

    pub fn save(&self, state: &MixerState) -> io::Result<()> {
        let content = serde_json::to_vec_pretty(state)?;
        // Um número infinito vira `null` no JSON e o arquivo não abriria mais.
        parse(&content)?;
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        self.back_up_current();
        write_atomically(&self.path, &content)
    }

    fn load_current(&self) -> Option<MixerState> {
        match read_state(&self.path) {
            Ok(state) => Some(state),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                tracing::error!(%error, path = %self.path.display(), "estado ilegível");
                if error.kind() == ErrorKind::InvalidData {
                    self.set_corrupt_aside();
                }
                None
            }
        }
    }

    fn set_corrupt_aside(&self) {
        if let Err(error) = fs::rename(&self.path, with_suffix(&self.path, ".corrupt")) {
            tracing::error!(%error, "não foi possível separar o estado corrompido");
        }
    }

    /// Copia em vez de renomear para que `state.json` nunca falte a quem lê, como o vigia.
    fn back_up_current(&self) {
        let Ok(content) = fs::read(&self.path) else {
            return;
        };
        if parse(&content).is_err() {
            return;
        }
        if let Err(error) = write_atomically(&self.backup_path(), &content) {
            tracing::warn!(%error, "não foi possível copiar o estado anterior");
        }
    }

    fn backup_path(&self) -> PathBuf {
        with_suffix(&self.path, ".bak")
    }
}

fn read_state(path: &Path) -> io::Result<MixerState> {
    parse(&fs::read(path)?)
}

fn parse(content: &[u8]) -> io::Result<MixerState> {
    serde_json::from_slice(content).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

fn write_atomically(path: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = with_suffix(path, ".tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(content)?;
    // Sem isto, a troca de nome pode chegar ao disco antes do conteúdo numa queda de energia.
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    name.into()
}

#[cfg(test)]
mod tests {
    use telstar_core::Level;
    use tempfile::TempDir;

    use super::*;

    fn store() -> (TempDir, StateStore) {
        let folder = tempfile::tempdir().unwrap();
        let store = StateStore::new(folder.path().join("nested").join("state.json"));
        (folder, store)
    }

    fn state_with_master(volume: f32) -> MixerState {
        let mut state = MixerState::default();
        state.master.monitor = Level::new(volume);
        state
    }

    #[test]
    fn a_missing_file_gives_the_default() {
        let (_folder, store) = store();
        assert_eq!(store.load(), MixerState::default());
    }

    #[test]
    fn a_saved_state_comes_back() {
        let (_folder, store) = store();
        store.save(&state_with_master(0.3)).unwrap();
        assert_eq!(store.load(), state_with_master(0.3));
        assert!(!with_suffix(&store.path, ".tmp").exists());
    }

    #[test]
    fn a_corrupt_file_without_backup_is_set_aside() {
        let (_folder, store) = store();
        store.save(&state_with_master(0.3)).unwrap();
        fs::write(&store.path, "{\"master\":").unwrap();

        assert_eq!(store.load(), MixerState::default());
        assert!(!store.path.exists());
        let aside = fs::read_to_string(with_suffix(&store.path, ".corrupt")).unwrap();
        assert_eq!(aside, "{\"master\":");
    }

    #[test]
    fn a_power_cut_that_damages_the_file_falls_back_to_the_previous_version() {
        for damaged in [vec![], vec![0; 900], b"{\"master\":{\"mon".to_vec()] {
            let (_folder, store) = store();
            store.save(&state_with_master(0.3)).unwrap();
            store.save(&state_with_master(0.4)).unwrap();
            fs::write(&store.path, damaged).unwrap();

            assert_eq!(store.load(), state_with_master(0.3));
            assert_eq!(store.load(), state_with_master(0.3), "a cópia continua lá");
        }
    }

    #[test]
    fn a_damaged_file_never_replaces_the_good_backup() {
        let (_folder, store) = store();
        store.save(&state_with_master(0.3)).unwrap();
        store.save(&state_with_master(0.4)).unwrap();
        fs::write(&store.path, [0; 100]).unwrap();
        store.save(&state_with_master(0.5)).unwrap();

        assert_eq!(read_state(&store.backup_path()).unwrap(), state_with_master(0.3));
    }

    #[test]
    fn a_state_that_would_not_open_again_is_not_saved() {
        let (_folder, store) = store();
        store.save(&state_with_master(0.3)).unwrap();
        let mut broken = state_with_master(0.4);
        broken.microphone.gate_threshold_db = f32::INFINITY;

        assert!(store.save(&broken).is_err());
        assert_eq!(store.load(), state_with_master(0.3));
    }
}
