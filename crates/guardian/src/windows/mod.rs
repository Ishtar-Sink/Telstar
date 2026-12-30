//! Adaptadores do Windows.

pub mod endpoints;
mod instance;
mod message;
pub mod policy_config;
mod session;

use std::process::ExitCode;

use crate::app_process::TelstarProcess;
use crate::ports::{AppProcess, PortResult};
use crate::runtime::{self, Folders, GAVE_UP_MESSAGE};
use crate::supervisor::Ending;

use endpoints::CoreAudio;
use instance::SingleInstance;

pub fn run() -> ExitCode {
    runtime::exit_code(supervise())
}

fn supervise() -> PortResult<()> {
    let mut app = TelstarProcess::beside_guardian()?;
    let Some(instance) = SingleInstance::acquire()? else {
        return app.start(runtime::asks_to_hide());
    };
    let folders =
        Folders::within(runtime::folder_in("LOCALAPPDATA")?, runtime::folder_in("APPDATA")?);
    runtime::start_log(&folders);

    let _com = endpoints::ComGuard::new()?;
    let ending = runtime::watch_over(app, CoreAudio, &folders, session::watch);

    // Antes do aviso, que espera o usuário: abrir o Telstar de novo precisa de um vigia novo.
    drop(instance);
    if ending == Ending::GaveUp {
        message::show_warning(GAVE_UP_MESSAGE);
    }
    Ok(())
}
