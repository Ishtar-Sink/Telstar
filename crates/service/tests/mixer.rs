mod support;

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use support::{store_in, FakeEngine, Fixture};
use telstar_core::{Command, CommandError, Devices, MixSelection, MixerState, MuteCue, MASTER};
use telstar_service::{CommandOrigin, MixerService, ServiceEvent};

fn set_volume(volume: f32) -> Command {
    Command::SetVolume { target: MASTER.into(), mix: MixSelection::Monitor, volume }
}

fn set_microphone_muted(mix: MixSelection, muted: bool) -> Command {
    Command::SetMuted { target: "mic".into(), mix, muted }
}

fn run(fixture: &Fixture, command: Command) -> MixerState {
    fixture.service.execute(command, CommandOrigin::Interface).unwrap()
}

#[test]
fn a_command_changes_the_state_and_reaches_the_engine() {
    let fixture = Fixture::new();
    let state = run(&fixture, set_volume(0.2));

    assert_eq!(state.master.monitor.volume(), 0.2);
    assert_eq!(fixture.service.state(), state);
    let synced = fixture.engine.synced.lock().unwrap();
    assert_eq!(*synced, [MixerState::default(), state]);
}

#[test]
fn a_rejected_command_changes_nothing() {
    let fixture = Fixture::new();
    let events = fixture.service.subscribe();
    let command = Command::RemoveChannel { id: "nope".into() };
    let result = fixture.service.execute(command, CommandOrigin::Controller);

    assert_eq!(result, Err(CommandError::UnknownChannel("nope".into())));
    assert_eq!(fixture.engine.synced.lock().unwrap().len(), 1);
    assert!(events.try_recv().is_err());
}

#[test]
fn flushing_saves_at_once_and_a_new_service_sees_it() {
    let fixture = Fixture::new();
    let state = run(&fixture, set_volume(0.2));
    fixture.service.flush();

    let reopened = MixerService::new(fixture.engine.clone(), fixture.store());
    assert_eq!(reopened.state(), state);
}

#[test]
fn dropping_the_service_saves_the_pending_change() {
    let fixture = Fixture::new();
    let state = run(&fixture, set_volume(0.2));
    let Fixture { service, folder, .. } = fixture;
    drop(service);

    let saved = std::fs::read(folder.path().join("state.json")).unwrap();
    assert_eq!(serde_json::from_slice::<MixerState>(&saved).unwrap(), state);
}

#[test]
fn changes_are_saved_in_the_background_without_waiting_for_them_to_stop() {
    let fixture = Fixture::new();
    let path = fixture.folder.path().join("state.json");
    let started = Instant::now();
    while !path.exists() {
        assert!(started.elapsed() < Duration::from_secs(30), "nunca gravou");
        let volume = (started.elapsed().as_millis() % 100) as f32 / 100.0;
        run(&fixture, set_volume(volume));
        thread::sleep(Duration::from_millis(10));
    }
    assert!(started.elapsed() >= Duration::from_millis(250));
}

#[test]
fn a_corrupt_file_opens_with_the_default() {
    let fixture = Fixture::new();
    std::fs::write(fixture.folder.path().join("state.json"), "lixo").unwrap();
    let service = MixerService::new(fixture.engine.clone(), fixture.store());

    assert_eq!(service.state(), MixerState::default());
    assert!(fixture.folder.path().join("state.json.corrupt").exists());
}

#[test]
fn the_cue_follows_the_microphone_on_the_stream() {
    let fixture = Fixture::new();
    let volume = MixerState::default().overlay.cue_volume;
    for muted in [true, true, false] {
        run(&fixture, set_microphone_muted(MixSelection::Stream, muted));
    }
    assert_eq!(
        *fixture.engine.cues.lock().unwrap(),
        [(MuteCue::Muted, volume), (MuteCue::Unmuted, volume)]
    );
}

#[test]
fn other_mutes_are_silent() {
    let fixture = Fixture::new();
    run(&fixture, set_microphone_muted(MixSelection::Monitor, false));
    run(&fixture, Command::ToggleMuted { target: "game".into(), mix: MixSelection::Both });
    assert!(fixture.engine.cues.lock().unwrap().is_empty());
}

#[test]
fn a_disabled_cue_is_silent() {
    let fixture = Fixture::new();
    let mut settings = MixerState::default().overlay;
    settings.cue_enabled = false;
    run(&fixture, Command::SetOverlay { settings });
    run(&fixture, set_microphone_muted(MixSelection::Both, true));
    assert!(fixture.engine.cues.lock().unwrap().is_empty());
}

#[test]
fn only_the_controller_gets_level_feedback() {
    let fixture = Fixture::new();
    let events = fixture.service.subscribe();
    run(&fixture, set_volume(0.2));
    fixture.service.execute(set_volume(0.3), CommandOrigin::Controller).unwrap();

    let received: Vec<_> = events.try_iter().collect();
    assert_eq!(received.len(), 3);
    assert!(matches!(received[0], ServiceEvent::StateChanged(_)));
    assert!(matches!(received[1], ServiceEvent::StateChanged(_)));
    let ServiceEvent::LevelFeedback(feedback) = &received[2] else {
        panic!("esperava a sobreposição: {:?}", received[2]);
    };
    assert_eq!((feedback.target.as_str(), feedback.volume), (MASTER, 0.3));
}

#[test]
fn turning_past_the_limit_still_shows_the_level() {
    let fixture = Fixture::new();
    run(&fixture, set_volume(1.0));
    let events = fixture.service.subscribe();
    fixture.service.execute(set_volume(1.0), CommandOrigin::Controller).unwrap();

    let received: Vec<_> = events.try_iter().collect();
    assert!(matches!(received[..], [ServiceEvent::LevelFeedback(_)]));
}

#[test]
fn events_follow_the_state_order_under_concurrency() {
    let fixture = Fixture::new();
    let events = fixture.service.subscribe();
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..50 {
                    let command =
                        Command::AddChannel { name: "Novo".into(), color: "#112233".into() };
                    run(&fixture, command);
                }
            });
        }
    });

    let counts: Vec<_> = events
        .try_iter()
        .map(|event| match event {
            ServiceEvent::StateChanged(state) => state.channels.len(),
            other => panic!("evento inesperado: {other:?}"),
        })
        .collect();
    let initial = MixerState::default().channels.len();
    assert_eq!(counts, (initial + 1..=initial + 400).collect::<Vec<_>>());
    let synced = fixture.engine.synced.lock().unwrap();
    assert!(synced.windows(2).all(|pair| pair[0].channels.len() < pair[1].channels.len()));
}

#[test]
fn the_receiver_loop_ends_with_the_service() {
    let fixture = Fixture::new();
    let events = fixture.service.subscribe();
    let service = Arc::downgrade(&fixture.service);
    drop(fixture);
    assert!(service.upgrade().is_none());
    assert_eq!(events.into_iter().count(), 0);
}

#[test]
fn devices_made_by_the_engine_take_their_roles_and_are_saved() {
    let own_devices = Devices { sink: Some("own.sink".into()), ..Devices::default() };
    let engine = Arc::new(FakeEngine { own_devices, ..FakeEngine::default() });
    let folder = tempfile::tempdir().unwrap();
    let store = store_in(&folder);
    let saved = Devices {
        sink: Some("cable".into()),
        monitor: Some("speakers".into()),
        ..Devices::default()
    };
    store.save(&MixerState { devices: saved, ..MixerState::default() }).unwrap();

    let service = MixerService::new(engine, store);
    service.flush();

    let devices = store_in(&folder).load().devices;
    assert_eq!(devices.sink.as_deref(), Some("own.sink"));
    assert_eq!(devices.monitor.as_deref(), Some("speakers"));
}
