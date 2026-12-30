//! Fim da sessão: o sistema pede a cada programa que encerre.

use std::process;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use super::pulse;
use crate::log;
use crate::runtime::SessionEvent;

const FALLBACK_TIMEOUT: Duration = Duration::from_secs(3);

pub fn watch(handler: Box<dyn Fn(SessionEvent) + Send>) {
    let mut signals = match Signals::new([SIGTERM, SIGINT, SIGHUP]) {
        Ok(signals) => signals,
        Err(error) => return log::write(&format!("sem aviso de encerramento: {error}")),
    };
    let spawned = thread::Builder::new().spawn(move || {
        if signals.forever().next().is_some() {
            let (done, finished) = mpsc::channel();
            handler(SessionEvent::Ending { done });
            let _ = finished.recv_timeout(FALLBACK_TIMEOUT);
            let _ = pulse::remove_program_sink();
            process::exit(0);
        }
    });
    if let Err(error) = spawned {
        log::write(&format!("sem aviso de encerramento: {error}"));
    }
}
