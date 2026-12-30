use std::time::Duration;

use crate::log;
use crate::ports::{
    AppProcess, AppStatus, AudioEndpoints, Health, PortResult, RecordStore, SettingsSource,
};
use crate::supervisor::{Decision, Destination, Ending, Step, Supervisor};
use crate::switch::OutputSwitch;

const RECONCILE_INTERVAL: Duration = Duration::from_secs(1);
/// Tempo máximo tentando devolver o som antes de o vigia sair.
const FINISH_TIMEOUT: Duration = Duration::from_secs(5);

/// Liga as decisões do supervisor ao mundo. O relógio e a saúde chegam como argumentos, então
/// nada aqui espera nem bloqueia.
pub struct Guardian<E, R, P, S> {
    supervisor: Supervisor,
    switch: OutputSwitch<E, R>,
    app: P,
    app_status: AppStatus,
    settings: S,
    destination: Destination,
    /// Última vez em que a saída padrão foi conferida.
    reconciled: Option<Duration>,
    finishing: Option<Finishing>,
    /// O sistema está encerrando a sessão.
    suspended: bool,
}

#[derive(Clone, Copy)]
struct Finishing {
    ending: Ending,
    deadline: Duration,
}

impl<E, R, P, S> Guardian<E, R, P, S>
where
    E: AudioEndpoints,
    R: RecordStore,
    P: AppProcess,
    S: SettingsSource,
{
    pub fn new(hidden: bool, endpoints: E, store: R, app: P, settings: S) -> Self {
        Self {
            supervisor: Supervisor::new(hidden),
            switch: OutputSwitch::new(endpoints, store),
            app,
            app_status: AppStatus::NotStarted,
            settings,
            destination: Destination::Speakers,
            reconciled: None,
            finishing: None,
            suspended: false,
        }
    }

    pub fn begin(&mut self, now: Duration, health: Health) {
        let decision = self.supervisor.begin(now, health);
        self.apply(now, decision);
    }

    /// Devolve o motivo quando for hora de sair.
    pub fn tick(&mut self, now: Duration, health: Option<Health>) -> Option<Ending> {
        if self.suspended {
            return None;
        }
        if self.finishing.is_none() {
            let app = self.observe_app();
            let decision = self.supervisor.tick(now, app, health);
            self.apply(now, decision);
        }
        let Finishing { ending, deadline } = self.finishing?;
        let is_done = report(self.move_sound(now, Destination::Speakers));
        (is_done || now >= deadline).then_some(ending)
    }

    /// Devolve o som já, porque o sistema vai desligar.
    pub fn suspend(&mut self, now: Duration) {
        self.suspended = true;
        report(self.move_sound(now, Destination::Speakers));
    }

    /// O desligamento foi cancelado.
    pub fn resume(&mut self) {
        self.suspended = false;
        self.reconciled = None;
    }

    fn observe_app(&mut self) -> AppStatus {
        let status = self.app.status();
        if status != self.app_status {
            log::write(&format!("app: {status:?}"));
            self.app_status = status;
        }
        status
    }

    fn apply(&mut self, now: Duration, decision: Decision) {
        // O som vem primeiro: abrir ou encerrar o app pode demorar.
        self.reconcile(now, decision.destination);
        match decision.step {
            None => {}
            Some(Step::StartApp { hidden }) => {
                log::write(if hidden { "abrindo o app escondido" } else { "abrindo o app" });
                report(self.app.start(hidden));
            }
            Some(Step::ShowRunningApp) => {
                log::write("o app já estava aberto");
                report(self.app.show_running());
            }
            Some(Step::KillApp) => {
                log::write("o app não responde; encerrando");
                report(self.app.kill());
            }
            Some(Step::Finish(ending)) => {
                log::write(&format!("encerrando o vigia: {ending:?}"));
                self.finishing = Some(Finishing { ending, deadline: now + FINISH_TIMEOUT });
            }
        }
    }

    fn reconcile(&mut self, now: Duration, destination: Destination) {
        let is_due =
            self.reconciled.is_none_or(|last| now.saturating_sub(last) >= RECONCILE_INTERVAL);
        if destination != self.destination || is_due {
            self.destination = destination;
            self.reconciled = Some(now);
            report(self.move_sound(now, destination));
        }
    }

    fn move_sound(&mut self, now: Duration, destination: Destination) -> PortResult<()> {
        let settings = self.settings.load();
        match destination {
            Destination::Speakers => self.switch.to_speakers(&settings),
            Destination::Cable => self.switch.to_cable(&settings, now),
        }
    }
}

fn report(result: PortResult<()>) -> bool {
    if let Err(error) = &result {
        log::write(&format!("falha: {error}"));
    }
    result.is_ok()
}
