use std::env::consts::EXE_SUFFIX;
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command};

use crate::ports::{AppProcess, AppStatus, PortError, PortResult};

pub const HIDDEN_ARGUMENT: &str = "--hidden";
const APP_EXECUTABLE: &str = "telstar";
/// Sem ela, o app aberto passaria a vez a um vigia e sairia, num ciclo sem fim.
const GUARDED_VARIABLE: &str = "TELSTAR_GUARDED";

pub struct TelstarProcess {
    executable: PathBuf,
    child: Option<Child>,
}

impl TelstarProcess {
    pub fn beside_guardian() -> PortResult<Self> {
        let executable =
            std::env::current_exe()?.with_file_name(format!("{APP_EXECUTABLE}{EXE_SUFFIX}"));
        Ok(Self { executable, child: None })
    }

    fn spawn(&self, hidden: bool) -> PortResult<Child> {
        let mut command = Command::new(&self.executable);
        command.env(GUARDED_VARIABLE, "1");
        if hidden {
            command.arg(HIDDEN_ARGUMENT);
        }
        Ok(command.spawn()?)
    }
}

impl AppProcess for TelstarProcess {
    fn start(&mut self, hidden: bool) -> PortResult<()> {
        self.child = None;
        self.child = Some(self.spawn(hidden)?);
        Ok(())
    }

    fn status(&mut self) -> AppStatus {
        match self.child.as_mut().map(Child::try_wait) {
            None => AppStatus::NotStarted,
            Some(Ok(None)) => AppStatus::Running,
            Some(Ok(Some(status))) => AppStatus::Exited(status.code()),
            Some(Err(_)) => AppStatus::Exited(None),
        }
    }

    fn kill(&mut self) -> PortResult<()> {
        self.child.as_mut().map_or(Ok(()), Child::kill)?;
        Ok(())
    }

    fn show_running(&mut self) -> PortResult<()> {
        // A segunda instância avisa a primeira, que mostra a janela, e sai sozinha.
        self.spawn(false).map(drop)
    }
}

impl From<io::Error> for PortError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}
