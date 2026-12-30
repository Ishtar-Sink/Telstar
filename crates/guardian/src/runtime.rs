//! O laço do vigia: junta a saúde do app e os avisos do sistema e entrega ao [`Guardian`].

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::app_process::{TelstarProcess, HIDDEN_ARGUMENT};
use crate::guardian::Guardian;
use crate::health::HttpProbe;
use crate::log;
use crate::ports::{AudioEndpoints, Health, HealthProbe, PortError, PortResult};
use crate::record::RecordFile;
use crate::settings::SettingsFile;
use crate::supervisor::Ending;

const DATA_FOLDER: &str = "dev.ishtarsink.telstar";
/// Com que frequência a saída do app é notada.
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const HEALTH_INTERVAL: Duration = Duration::from_secs(1);

pub const GAVE_UP_MESSAGE: &str = "O Telstar fechou várias vezes seguidas e não será reaberto \
sozinho.\n\nO som está saindo direto nas caixas, com o volume reduzido por segurança. Para tentar \
de novo, abra o Telstar.";

pub enum SessionEvent {
    /// O sistema só segue depois de `done` ou do prazo.
    Ending { done: Sender<()> },
    /// Outro programa cancelou o desligamento.
    Kept,
}

/// As mesmas pastas que o app usa.
pub struct Folders {
    /// Dados que não saem deste computador.
    pub local: PathBuf,
    pub settings: PathBuf,
}

impl Folders {
    pub fn within(local: PathBuf, settings: PathBuf) -> Self {
        Self { local: local.join(DATA_FOLDER), settings: settings.join(DATA_FOLDER) }
    }
}

enum Event {
    Health(Health),
    Session(SessionEvent),
}

pub fn asks_to_hide() -> bool {
    std::env::args().skip(1).any(|argument| argument == HIDDEN_ARGUMENT)
}

pub fn exit_code(result: PortResult<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::write(&format!("o vigia não abriu: {error}"));
            ExitCode::FAILURE
        }
    }
}

pub fn start_log(folders: &Folders) {
    log::start(folders.local.join("logs").join("guardian.log"));
    std::panic::set_hook(Box::new(|panic| log::write(&format!("pânico: {panic}"))));
    log::write("vigia aberto");
}

/// Cuida do app até a hora de sair. `watch_session` liga o aviso de fim de sessão do sistema.
pub fn watch_over(
    app: TelstarProcess,
    endpoints: impl AudioEndpoints,
    folders: &Folders,
    watch_session: impl FnOnce(Box<dyn Fn(SessionEvent) + Send>),
) -> Ending {
    let mut guardian = Guardian::new(
        asks_to_hide(),
        endpoints,
        RecordFile::new(folders.local.join("guardian.json")),
        app,
        SettingsFile::new(folders.settings.join("state.json")),
    );
    let (sender, events) = mpsc::channel();
    watch_session({
        let sender = sender.clone();
        Box::new(move |event| {
            let _ = sender.send(Event::Session(event));
        })
    });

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
        let health = match next(&events) {
            Some(Event::Health(sample)) => Some(sample),
            Some(Event::Session(SessionEvent::Ending { done })) => {
                log::write("o sistema está encerrando a sessão");
                guardian.suspend(clock.elapsed());
                let _ = done.send(());
                None
            }
            Some(Event::Session(SessionEvent::Kept)) => {
                guardian.resume();
                None
            }
            None => None,
        };
        if let Some(ending) = guardian.tick(clock.elapsed(), health) {
            return ending;
        }
    }
}

fn next(events: &Receiver<Event>) -> Option<Event> {
    events.recv_timeout(POLL_INTERVAL).ok()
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

pub fn folder_in(variable: &str) -> PortResult<PathBuf> {
    std::env::var_os(variable)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| PortError(format!("{variable} não está definida")))
}
