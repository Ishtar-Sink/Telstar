mod support;

use std::time::Duration;

use guardian::guardian::Guardian;
use guardian::ports::{AppStatus, Health};
use guardian::supervisor::Ending;
use support::*;

const POLL: u64 = 200;

struct Session {
    pc: Shared,
    guardian: Guardian<Shared, Shared, Shared, Shared>,
    now: u64,
}

impl Session {
    fn begin(pc: Shared, hidden: bool, health: Health) -> Self {
        let port = || pc.clone();
        let mut guardian = Guardian::new(hidden, port(), port(), port(), port());
        guardian.begin(Duration::ZERO, health);
        Self { pc, guardian, now: 0 }
    }

    fn healthy() -> Self {
        let mut session = Self::begin(Shared::new(), false, Health::Unreachable);
        session.run(4, Health::Audible);
        assert_eq!(session.pc.defaults(), [CABLE; 3]);
        session.pc.take_calls();
        session
    }

    fn poll(&mut self, health: Option<Health>) -> Option<Ending> {
        self.now += POLL;
        self.guardian.tick(Duration::from_millis(self.now), health)
    }

    /// Um segundo por vez, com uma consulta de saúde em cada.
    fn run(&mut self, seconds: u64, health: Health) -> Option<Ending> {
        for step in 0..seconds * 1_000 / POLL {
            let sample = (step % (1_000 / POLL) == 0).then_some(health);
            if let Some(ending) = self.poll(sample) {
                return Some(ending);
            }
        }
        None
    }

    fn app_exits(&self, code: i32) {
        self.pc.edit(|pc| pc.app = AppStatus::Exited(Some(code)));
    }
}

#[test]
fn a_boot_on_the_cable_gives_the_sound_back_before_opening_the_app() {
    let pc = Shared::new();
    pc.choose_default(CABLE);
    let session = Session::begin(pc, true, Health::Unreachable);
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(session.pc.take_calls().last(), Some(&Call::Start { hidden: true }));
}

#[test]
fn a_crash_moves_the_sound_on_the_next_poll_and_the_app_comes_back() {
    let mut session = Session::healthy();
    session.app_exits(-1);
    session.poll(None);
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(session.pc.volume_of(SPEAKERS), SAFE);

    session.run(2, Health::Unreachable);
    assert!(session.pc.take_calls().contains(&Call::Start { hidden: true }));
    session.run(4, Health::Audible);
    assert_eq!(session.pc.defaults(), [CABLE; 3]);
    assert_eq!(session.pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_hung_app_is_replaced() {
    let mut session = Session::healthy();
    session.run(3, Health::Unreachable);
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    session.run(15, Health::Unreachable);
    let calls = session.pc.take_calls();
    let killed = calls.iter().position(|call| *call == Call::Kill).unwrap();
    assert!(calls[killed..].contains(&Call::Start { hidden: true }));
}

#[test]
fn an_unplugged_device_does_not_restart_the_app() {
    let mut session = Session::healthy();
    session.run(30, Health::Silent);
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    let calls = session.pc.take_calls();
    assert!(!calls.iter().any(|call| matches!(call, Call::Start { .. } | Call::Kill)));
}

#[test]
fn a_normal_exit_gives_the_sound_back_and_ends() {
    let mut session = Session::healthy();
    session.app_exits(0);
    assert_eq!(session.poll(None), Some(Ending::AppClosed));
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
}

#[test]
fn the_end_waits_for_the_sound_but_not_forever() {
    let mut session = Session::healthy();
    session.app_exits(0);
    session.pc.edit(|pc| pc.broken = Some(Break::SetVolume));
    assert_eq!(session.poll(None), None);
    session.pc.edit(|pc| pc.broken = None);
    assert_eq!(session.poll(None), Some(Ending::AppClosed));

    let mut session = Session::healthy();
    session.app_exits(0);
    session.pc.edit(|pc| pc.broken = Some(Break::SetVolume));
    assert_eq!(session.run(6, Health::Unreachable), Some(Ending::AppClosed));
}

#[test]
fn an_app_that_always_crashes_ends_with_sound_on_the_speakers() {
    let mut session = Session::healthy();
    let mut ending = None;
    while ending.is_none() {
        assert!(session.now < 120_000);
        session.app_exits(3);
        ending = session.poll(None);
    }
    assert_eq!(ending, Some(Ending::GaveUp));
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(session.pc.volume_of(SPEAKERS), SAFE);
}

#[test]
fn a_shutdown_gives_the_sound_back_and_restarts_nothing() {
    let mut session = Session::healthy();
    session.guardian.suspend(Duration::from_millis(session.now));
    assert_eq!(session.pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(session.pc.volume_of(SPEAKERS), SAFE);

    session.pc.take_calls();
    session.app_exits(1);
    session.run(5, Health::Audible);
    assert_eq!(session.pc.take_calls(), []);
}

#[test]
fn a_cancelled_shutdown_resumes() {
    let mut session = Session::healthy();
    session.guardian.suspend(Duration::from_millis(session.now));
    session.guardian.resume();
    session.run(3, Health::Audible);
    assert_eq!(session.pc.defaults(), [CABLE; 3]);
    assert_eq!(session.pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_running_app_is_adopted() {
    let pc = Shared::new();
    pc.choose_default(CABLE);
    let session = Session::begin(pc, false, Health::Audible);
    assert_eq!(session.pc.defaults(), [CABLE; 3]);
    let calls = session.pc.take_calls();
    assert!(calls.contains(&Call::ShowRunning));
    assert!(!calls.iter().any(|call| matches!(call, Call::Start { .. })));
}
