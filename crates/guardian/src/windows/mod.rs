//! Adaptadores do Windows e o laço principal.

pub mod endpoints;
mod instance;
mod message;
pub mod policy_config;
mod process;
mod session;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::guardian::Guardian;
use crate::health::HttpProbe;
use crate::log;
use crate::ports::{AppProcess, Health, HealthProbe, PortResult};
use crate::record::RecordFile;
use crate::settings::SettingsFile;
use crate::supervisor::Ending;

use endpoints::CoreAudio;
use instance::SingleInstance;
use process::TelstarProcess;
use session::SessionEvent;

const DATA_FOLDER: &str = "dev.ishtarsink.telstar";
const HIDDEN_ARGUMENT: &str = "--hidden";
/// Com que frequência a saída do app é notada.
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const HEALTH_INTERVAL: Duration = Duration::from_secs(1);

const GAVE_UP_MESSAGE: &str = "O Telstar fechou várias vezes seguidas e não será reaberto \
sozinho.\n\nO som está saindo direto nas caixas, com o volume reduzido por segurança. Para tentar \
de novo, abra o Telstar.";

enum Event {
    Health(Health),
    Session(SessionEvent),
}

pub fn run() -> ExitCode {
    let hidden = std::env::args().skip(1).any(|argument| argument == HIDDEN_ARGUMENT);
    match supervise(hidden) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::write(&format!("o vigia não abriu: {error}"));
            ExitCode::FAILURE
        }
    }
}

fn supervise(hidden: bool) -> PortResult<()> {
    let mut app = TelstarProcess::beside_guardian()?;
    let Some(instance) = SingleInstance::acquire()? else {
        return app.start(hidden);
    };
    let local = data_folder("LOCALAPPDATA")?;
    log::start(local.join("logs").join("guardian.log"));
    log_panics();
    log::write("vigia aberto");

    let _com = endpoints::ComGuard::new()?;
    let guardian = Guardian::new(
        hidden,
        CoreAudio,
        RecordFile::new(local.join("guardian.json")),
        app,
        SettingsFile::new(data_folder("APPDATA")?.join("state.json")),
    );
    let (sender, events) = mpsc::channel();
    session::watch({
        let sender = sender.clone();
        move |event| {
            let _ = sender.send(Event::Session(event));
        }
    });
    let ending = watch_over(guardian, sender, &events);

    // Antes do aviso, que espera o usuário: abrir o Telstar de novo precisa de um vigia novo.
    drop(instance);
    if ending == Ending::GaveUp {
        message::show_warning(GAVE_UP_MESSAGE);
    }
    Ok(())
}

type WindowsGuardian = Guardian<CoreAudio, RecordFile, TelstarProcess, SettingsFile>;

fn watch_over(
    mut guardian: WindowsGuardian,
    sender: Sender<Event>,
    events: &Receiver<Event>,
) -> Ending {
    let clock = Instant::now();
    let probe = HttpProbe::default();
    guardian.begin(clock.elapsed(), probe.check());
    // Uma consulta pode levar segundos com o app travado; noutra thread, não atrasa a reação à
    // queda dele.
    let poller = {
        let sender = sender.clone();
        thread::Builder::new().spawn(move || poll_health(&probe, &sender))
    };
    if let Err(error) = poller {
        log::write(&format!("sem consulta de saúde: {error}"));
    }
    // `sender` segue vivo até o fim do laço: com o canal fechado, `recv_timeout` não esperaria.
    loop {
        let mut health = None;
        match events.recv_timeout(POLL_INTERVAL) {
            Ok(Event::Health(sample)) => health = Some(sample),
            Ok(Event::Session(SessionEvent::Ending { done })) => {
                log::write("o Windows está encerrando a sessão");
                guardian.suspend(clock.elapsed());
                let _ = done.send(());
            }
            Ok(Event::Session(SessionEvent::Kept)) => guardian.resume(),
            Err(_) => {}
        }
        if let Some(ending) = guardian.tick(clock.elapsed(), health) {
            return ending;
        }
    }
}

fn poll_health(probe: &HttpProbe, sender: &Sender<Event>) {
    loop {
        let started = Instant::now();
        if sender.send(Event::Health(probe.check())).is_err() {
            return;
        }
        thread::sleep(HEALTH_INTERVAL.saturating_sub(started.elapsed()));
    }
}

fn data_folder(variable: &str) -> PortResult<PathBuf> {
    std::env::var_os(variable)
        .map(|folder| PathBuf::from(folder).join(DATA_FOLDER))
        .ok_or_else(|| crate::ports::PortError(format!("{variable} não está definida")))
}

fn log_panics() {
    std::panic::set_hook(Box::new(|panic| log::write(&format!("pânico: {panic}"))));
}
