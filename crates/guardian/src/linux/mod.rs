//! Adaptadores do Linux, com PipeWire.

mod instance;
pub mod pulse;
mod session;

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use crate::app_process::TelstarProcess;
use crate::log;
use crate::ports::{AppProcess, PortResult};
use crate::runtime::{self, Folders, GAVE_UP_MESSAGE};
use crate::supervisor::Ending;

use instance::SingleInstance;
use pulse::Pulse;

pub fn run() -> ExitCode {
    runtime::exit_code(supervise())
}

fn supervise() -> PortResult<()> {
    let mut app = TelstarProcess::beside_guardian()?;
    let Some(instance) = SingleInstance::acquire()? else {
        return app.start(runtime::asks_to_hide());
    };
    let folders = Folders::within(
        folder("XDG_DATA_HOME", ".local/share")?,
        folder("XDG_CONFIG_HOME", ".config")?,
    );
    runtime::start_log(&folders);

    let ending = runtime::watch_over(app, Pulse, &folders, session::watch);

    // Só agora, com o som já nas caixas: ela segura os programas quando o app cai.
    if let Err(error) = pulse::remove_program_sink() {
        log::write(&format!("a entrada virtual ficou aberta: {error}"));
    }
    drop(instance);
    if ending == Ending::GaveUp {
        warn(GAVE_UP_MESSAGE);
    }
    Ok(())
}

fn folder(variable: &str, within_home: &str) -> PortResult<PathBuf> {
    runtime::folder_in(variable)
        .or_else(|_| runtime::folder_in("HOME").map(|home| home.join(within_home)))
}

fn warn(text: &str) {
    let shown = Command::new("notify-send")
        .args(["--app-name=Telstar", "--icon=telstar", "--urgency=critical", "Telstar", text])
        .status();
    if let Err(error) = shown {
        log::write(&format!("aviso não exibido: {error}"));
    }
}
