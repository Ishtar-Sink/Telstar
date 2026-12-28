//! Quando abrir, matar e reabrir o app, e onde o som deve estar enquanto isso. Sem E/S: recebe o
//! que foi observado e devolve o que fazer.

use std::time::Duration;

use crate::ports::{AppStatus, Health};

/// Falhas seguidas até considerar o app travado e devolver o som.
const FAILURES_TO_FALL_BACK: u32 = 3;
/// Respostas boas seguidas até confiar o som ao app.
const AUDIBLE_CHECKS_TO_TAKE_OVER: u32 = 2;
/// Travado por mais este tempo, o app é encerrado.
const HANG_GRACE: Duration = Duration::from_secs(10);
/// Um app que nunca respondeu pode só estar abrindo num PC recém-ligado.
const STARTUP_GRACE: Duration = Duration::from_secs(60);
const HEALTHY_TIME: Duration = Duration::from_secs(60);
/// Espera antes de cada reabertura; depois da última, o vigia desiste.
const BACKOFF: [Duration; 5] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(15),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Speakers,
    Cable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    StartApp { hidden: bool },
    ShowRunningApp,
    KillApp,
    Finish(Ending),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// O usuário encerrou o app.
    AppClosed,
    /// O app cai sempre que abre.
    GaveUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    pub destination: Destination,
    pub step: Option<Step>,
}

pub struct Supervisor {
    hidden: bool,
    phase: Phase,
    watch: Watch,
    quick_failures: usize,
}

#[derive(Clone, Copy)]
enum Phase {
    /// Processo aberto por este vigia.
    Supervised {
        started: Duration,
    },
    /// O app já estava aberto quando o vigia chegou; só a API diz se ele vive.
    Adopted,
    Waiting {
        until: Duration,
    },
    Finished,
}

/// O que as consultas de saúde disseram desde que o app abriu.
struct Watch {
    destination: Destination,
    failures: u32,
    audible_streak: u32,
    has_responded: bool,
    responsive_since: Option<Duration>,
    hung_since: Option<Duration>,
}

impl Watch {
    fn new(destination: Destination) -> Self {
        Self {
            destination,
            failures: 0,
            audible_streak: 0,
            has_responded: false,
            responsive_since: None,
            hung_since: None,
        }
    }

    fn observe(&mut self, now: Duration, health: Health) {
        if health == Health::Unreachable {
            self.audible_streak = 0;
            self.responsive_since = None;
            self.failures += 1;
            if self.failures >= FAILURES_TO_FALL_BACK {
                self.destination = Destination::Speakers;
                self.hung_since.get_or_insert(now);
            }
            return;
        }
        self.has_responded = true;
        self.failures = 0;
        self.hung_since = None;
        self.responsive_since.get_or_insert(now);
        if health == Health::Silent {
            self.audible_streak = 0;
            self.destination = Destination::Speakers;
            return;
        }
        self.audible_streak += 1;
        if self.audible_streak >= AUDIBLE_CHECKS_TO_TAKE_OVER {
            self.destination = Destination::Cable;
        }
    }

    fn has_lasted(since: Option<Duration>, now: Duration, time: Duration) -> bool {
        since.is_some_and(|since| now.saturating_sub(since) >= time)
    }
}

impl Supervisor {
    /// `hidden` vale só para a primeira abertura: reabrir depois de uma queda nunca põe uma
    /// janela na frente do usuário.
    pub fn new(hidden: bool) -> Self {
        Self {
            hidden,
            phase: Phase::Finished,
            watch: Watch::new(Destination::Speakers),
            quick_failures: 0,
        }
    }

    pub fn begin(&mut self, now: Duration, health: Health) -> Decision {
        if health == Health::Unreachable {
            return self.start(now, self.hidden);
        }
        self.phase = Phase::Adopted;
        if health == Health::Audible {
            // O som já está com o app: devolvê-lo às caixas agora seria uma interrupção à toa.
            self.watch.destination = Destination::Cable;
        }
        self.decide((!self.hidden).then_some(Step::ShowRunningApp))
    }

    pub fn tick(&mut self, now: Duration, app: AppStatus, health: Option<Health>) -> Decision {
        match self.phase {
            Phase::Finished => self.decide(None),
            Phase::Waiting { until } if now >= until => self.start(now, true),
            Phase::Waiting { .. } => self.decide(None),
            Phase::Supervised { started } => match app {
                AppStatus::Exited(Some(0)) => self.finish(Ending::AppClosed),
                AppStatus::Exited(_) | AppStatus::NotStarted => self.app_failed(now),
                AppStatus::Running => {
                    self.observe(now, health);
                    self.kill_when_hung(now, started)
                }
            },
            Phase::Adopted => {
                self.observe(now, health);
                if self.watch.hung_since.is_some() {
                    self.app_failed(now)
                } else {
                    self.decide(None)
                }
            }
        }
    }

    fn observe(&mut self, now: Duration, health: Option<Health>) {
        if let Some(health) = health {
            self.watch.observe(now, health);
        }
        if Watch::has_lasted(self.watch.responsive_since, now, HEALTHY_TIME) {
            self.quick_failures = 0;
        }
    }

    fn kill_when_hung(&mut self, now: Duration, started: Duration) -> Decision {
        let may_be_opening =
            !self.watch.has_responded && now.saturating_sub(started) < STARTUP_GRACE;
        if may_be_opening || !Watch::has_lasted(self.watch.hung_since, now, HANG_GRACE) {
            return self.decide(None);
        }
        // Se o processo resistir, tenta de novo depois de outra espera igual.
        self.watch.hung_since = Some(now);
        self.decide(Some(Step::KillApp))
    }

    fn app_failed(&mut self, now: Duration) -> Decision {
        self.watch = Watch::new(Destination::Speakers);
        let Some(wait) = BACKOFF.get(self.quick_failures) else {
            return self.finish(Ending::GaveUp);
        };
        self.quick_failures += 1;
        self.phase = Phase::Waiting { until: now + *wait };
        self.decide(None)
    }

    fn start(&mut self, now: Duration, hidden: bool) -> Decision {
        self.phase = Phase::Supervised { started: now };
        self.watch = Watch::new(Destination::Speakers);
        self.decide(Some(Step::StartApp { hidden }))
    }

    fn finish(&mut self, ending: Ending) -> Decision {
        self.phase = Phase::Finished;
        self.watch = Watch::new(Destination::Speakers);
        self.decide(Some(Step::Finish(ending)))
    }

    fn decide(&self, step: Option<Step>) -> Decision {
        Decision { destination: self.watch.destination, step }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRASH: AppStatus = AppStatus::Exited(Some(-1_073_741_819));

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn started() -> Supervisor {
        let mut supervisor = Supervisor::new(false);
        supervisor.begin(at(0), Health::Unreachable);
        supervisor
    }

    fn check(supervisor: &mut Supervisor, second: u64, health: Health) -> Decision {
        supervisor.tick(at(second), AppStatus::Running, Some(health))
    }

    fn audible() -> Supervisor {
        let mut supervisor = started();
        check(&mut supervisor, 1, Health::Audible);
        check(&mut supervisor, 2, Health::Audible);
        supervisor
    }

    #[test]
    fn the_first_start_obeys_the_hidden_argument() {
        for hidden in [true, false] {
            let decision = Supervisor::new(hidden).begin(at(0), Health::Unreachable);
            assert_eq!(decision.step, Some(Step::StartApp { hidden }));
            assert_eq!(decision.destination, Destination::Speakers);
        }
    }

    #[test]
    fn restarts_after_a_crash_are_always_hidden() {
        let mut supervisor = started();
        let crash = supervisor.tick(at(5), CRASH, None);
        assert_eq!(crash, Decision { destination: Destination::Speakers, step: None });
        assert_eq!(supervisor.tick(at(5), CRASH, None).step, None);
        let restart = supervisor.tick(at(6), CRASH, None);
        assert_eq!(restart.step, Some(Step::StartApp { hidden: true }));
    }

    #[test]
    fn the_cable_needs_two_audible_checks_in_a_row() {
        let mut supervisor = started();
        let mut destination = |second, health| check(&mut supervisor, second, health).destination;
        assert_eq!(destination(1, Health::Audible), Destination::Speakers);
        assert_eq!(destination(2, Health::Silent), Destination::Speakers);
        assert_eq!(destination(3, Health::Audible), Destination::Speakers);
        assert_eq!(destination(4, Health::Audible), Destination::Cable);
    }

    #[test]
    fn a_silent_app_gives_the_sound_back_without_a_restart() {
        let mut supervisor = audible();
        for second in 3..200 {
            let decision = check(&mut supervisor, second, Health::Silent);
            assert_eq!(decision, Decision { destination: Destination::Speakers, step: None });
        }
        check(&mut supervisor, 200, Health::Audible);
        assert_eq!(check(&mut supervisor, 201, Health::Audible).destination, Destination::Cable);
    }

    #[test]
    fn a_hung_app_loses_the_sound_and_is_killed_later() {
        let mut supervisor = audible();
        for second in [3, 4] {
            let decision = check(&mut supervisor, second, Health::Unreachable);
            assert_eq!(decision.destination, Destination::Cable);
        }
        let decision = check(&mut supervisor, 5, Health::Unreachable);
        assert_eq!(decision, Decision { destination: Destination::Speakers, step: None });
        assert_eq!(check(&mut supervisor, 14, Health::Unreachable).step, None);
        let decision = check(&mut supervisor, 15, Health::Unreachable);
        assert_eq!(decision.step, Some(Step::KillApp));
        assert_eq!(check(&mut supervisor, 16, Health::Unreachable).step, None);
        assert_eq!(check(&mut supervisor, 25, Health::Unreachable).step, Some(Step::KillApp));
    }

    #[test]
    fn an_app_that_recovers_from_a_hang_is_not_killed() {
        let mut supervisor = audible();
        for second in 3..10 {
            check(&mut supervisor, second, Health::Unreachable);
        }
        check(&mut supervisor, 10, Health::Audible);
        assert_eq!(check(&mut supervisor, 20, Health::Audible).destination, Destination::Cable);
    }

    #[test]
    fn a_slow_start_is_not_a_hang() {
        let mut supervisor = started();
        for second in 1..60 {
            assert_eq!(check(&mut supervisor, second, Health::Unreachable).step, None);
        }
        assert_eq!(check(&mut supervisor, 60, Health::Unreachable).step, Some(Step::KillApp));
    }

    #[test]
    fn a_normal_exit_ends_the_guardian() {
        let decision = audible().tick(at(3), AppStatus::Exited(Some(0)), None);
        let expected = Step::Finish(Ending::AppClosed);
        assert_eq!(decision, Decision { destination: Destination::Speakers, step: Some(expected) });
    }

    #[test]
    fn restarts_wait_longer_each_time_and_then_stop() {
        let mut supervisor = started();
        let mut now = at(0);
        for wait in [1, 2, 4, 8, 15] {
            assert_eq!(supervisor.tick(now, CRASH, None).step, None);
            let early = now + at(wait) - Duration::from_millis(1);
            assert_eq!(supervisor.tick(early, CRASH, None).step, None);
            now += at(wait);
            let restart = supervisor.tick(now, CRASH, None);
            assert_eq!(restart.step, Some(Step::StartApp { hidden: true }));
        }
        let decision = supervisor.tick(now, CRASH, None);
        assert_eq!(decision.step, Some(Step::Finish(Ending::GaveUp)));
        assert_eq!(decision.destination, Destination::Speakers);
        assert_eq!(supervisor.tick(now + at(60), CRASH, None).step, None);
    }

    #[test]
    fn a_minute_of_health_forgives_past_failures() {
        let mut supervisor = started();
        for round in 0..20 {
            let start = round * 100;
            for second in 1..=61 {
                check(&mut supervisor, start + second, Health::Audible);
            }
            supervisor.tick(at(start + 62), CRASH, None);
            let restart = supervisor.tick(at(start + 63), CRASH, None);
            assert_eq!(restart.step, Some(Step::StartApp { hidden: true }));
        }
    }

    #[test]
    fn an_app_that_does_not_even_start_counts_as_a_failure() {
        let mut supervisor = started();
        assert_eq!(supervisor.tick(at(0), AppStatus::NotStarted, None).step, None);
        let retry = supervisor.tick(at(1), AppStatus::NotStarted, None);
        assert_eq!(retry.step, Some(Step::StartApp { hidden: true }));
    }

    #[test]
    fn a_running_app_is_adopted_without_interrupting_the_sound() {
        let mut supervisor = Supervisor::new(false);
        let decision = supervisor.begin(at(0), Health::Audible);
        assert_eq!(
            decision,
            Decision { destination: Destination::Cable, step: Some(Step::ShowRunningApp) }
        );
        assert_eq!(Supervisor::new(true).begin(at(0), Health::Silent).step, None);

        for second in 1..=3 {
            supervisor.tick(at(second), AppStatus::NotStarted, Some(Health::Unreachable));
        }
        let restart = supervisor.tick(at(4), AppStatus::NotStarted, None);
        assert_eq!(restart.step, Some(Step::StartApp { hidden: true }));
    }
}
