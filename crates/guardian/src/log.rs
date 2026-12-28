use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::files::with_suffix;

const SIZE_LIMIT: u64 = 512 * 1024;

static LOG: OnceLock<Mutex<Log>> = OnceLock::new();

/// Passa a gravar em `path`. Antes disso, `write` não faz nada.
pub fn start(path: PathBuf) {
    let _ = LOG.set(Mutex::new(Log::new(path)));
}

/// O registro nunca atrapalha o vigia: falhas de disco são ignoradas.
pub fn write(message: &str) {
    if let Some(log) = LOG.get() {
        log.lock().unwrap_or_else(PoisonError::into_inner).write(message);
    }
}

struct Log {
    path: PathBuf,
    file: Option<File>,
    last: String,
}

impl Log {
    fn new(path: PathBuf) -> Self {
        Self { path, file: None, last: String::new() }
    }

    fn write(&mut self, message: &str) {
        // Uma falha que se repete a cada segundo encheria o arquivo com a mesma linha.
        if message == self.last {
            return;
        }
        self.last = message.into();
        self.rotate_when_full();
        if self.file.is_none() {
            self.file = self.open();
        }
        let seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        if let Some(file) = &mut self.file {
            let _ = writeln!(file, "{} {message}", timestamp(seconds));
        }
    }

    fn open(&self) -> Option<File> {
        fs::create_dir_all(self.path.parent()?).ok()?;
        OpenOptions::new().create(true).append(true).open(&self.path).ok()
    }

    fn rotate_when_full(&mut self) {
        let size = fs::metadata(&self.path).map_or(0, |metadata| metadata.len());
        if size >= SIZE_LIMIT {
            self.file = None;
            let _ = fs::rename(&self.path, with_suffix(&self.path, ".old"));
        }
    }
}

/// UTC em ISO 8601, sem trazer uma biblioteca de datas para o vigia.
fn timestamp(seconds: u64) -> String {
    let (day, time) = (seconds / 86_400, seconds % 86_400);
    // Algoritmo "civil from days", de Howard Hinnant: anos começam em março.
    let shifted = day + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day_of_month = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day_of_month:02}T{:02}:{:02}:{:02}Z",
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_match_the_calendar() {
        assert_eq!(timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(timestamp(1_798_675_199), "2026-12-30T23:59:59Z");
    }

    #[test]
    fn a_full_log_is_rotated_and_repeats_are_dropped() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("logs").join("guardian.log");
        let mut log = Log::new(path.clone());
        log.write("um");
        log.write("um");
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 1);

        fs::write(&path, vec![b'x'; SIZE_LIMIT as usize]).unwrap();
        log.write("dois");
        assert!(fs::read_to_string(&path).unwrap().ends_with(" dois\n"));
        assert!(with_suffix(&path, ".old").exists());
    }
}
