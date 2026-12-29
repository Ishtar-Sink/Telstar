mod support;

use std::time::Duration;

use guardian::ports::{OutputKind, Role};
use guardian::record::Record;
use guardian::switch::OutputSwitch;
use support::*;

type Switch = OutputSwitch<Shared, Shared>;

fn switch(pc: &Shared) -> Switch {
    OutputSwitch::new(pc.clone(), pc.clone())
}

fn to_speakers(pc: &Shared, switch: &mut Switch) {
    let settings = pc.0.borrow().settings.clone();
    switch.to_speakers(&settings).unwrap();
}

fn to_cable(pc: &Shared, switch: &mut Switch, milliseconds: u64) {
    let settings = pc.0.borrow().settings.clone();
    switch.to_cable(&settings, Duration::from_millis(milliseconds)).unwrap();
}

fn on_cable(pc: &Shared) -> Switch {
    let mut switch = switch(pc);
    to_cable(pc, &mut switch, 0);
    assert_eq!(pc.defaults(), [CABLE; 3]);
    pc.take_calls();
    switch
}

#[test]
fn the_volume_is_saved_then_lowered_and_only_then_the_output_changes() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);

    let calls = pc.take_calls();
    let Call::Save(saved) = &calls[0] else { panic!("{calls:?}") };
    assert_eq!(saved.volumes[0].original, NORMAL);
    assert_eq!(calls[1], Call::SetVolume(SPEAKERS.into(), SAFE));
    let defaults = Role::ALL.map(|role| Call::SetDefault(SPEAKERS.into(), role));
    assert_eq!(calls[2..5], defaults);
}

#[test]
fn the_volume_comes_back_after_the_streams_move() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);

    to_cable(&pc, &mut switch, 5_000);
    to_cable(&pc, &mut switch, 5_699);
    assert_eq!(pc.defaults(), [CABLE; 3]);
    assert_eq!(pc.volume_of(SPEAKERS), SAFE);
    to_cable(&pc, &mut switch, 5_700);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
    assert!(pc.0.borrow().disk.volumes.is_empty());
}

#[test]
fn a_quieter_speaker_is_never_raised() {
    let pc = Shared::new();
    pc.edit(|pc| pc.volumes.insert(SPEAKERS.into(), -40.0));
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.volume_of(SPEAKERS), -40.0);
    to_cable(&pc, &mut switch, 1_000);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.volume_of(SPEAKERS), -40.0);
}

#[test]
fn a_silent_mix_goes_to_the_minimum_of_the_device() {
    for gain in [0.0, 1e-30, -1.0] {
        let pc = Shared::new();
        pc.edit(|pc| pc.settings.fallback_gain = gain);
        let mut switch = on_cable(&pc);
        to_speakers(&pc, &mut switch);
        assert_eq!(pc.volume_of(SPEAKERS), -60.0);
    }
}

#[test]
fn a_volume_changed_by_the_user_during_the_fallback_stays() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);
    pc.edit(|pc| pc.volumes.insert(SPEAKERS.into(), -12.0));

    to_cable(&pc, &mut switch, 1_000);
    to_cable(&pc, &mut switch, 2_000);
    to_cable(&pc, &mut switch, 5_000);
    assert_eq!(pc.volume_of(SPEAKERS), -12.0);
    assert!(pc.0.borrow().disk.volumes.is_empty());
}

#[test]
fn a_passing_volume_of_a_device_that_just_returned_is_not_mistaken_for_the_user() {
    for falls_again in [false, true] {
        let pc = Shared::new();
        let mut switch = on_cable(&pc);
        to_speakers(&pc, &mut switch);
        to_cable(&pc, &mut switch, 1_000);
        pc.edit(|pc| pc.volumes.insert(SPEAKERS.into(), 0.0));
        to_cable(&pc, &mut switch, 2_000);
        if falls_again {
            to_speakers(&pc, &mut switch);
            assert_eq!(pc.volume_of(SPEAKERS), SAFE);
            to_cable(&pc, &mut switch, 3_000);
        } else {
            pc.edit(|pc| pc.volumes.insert(SPEAKERS.into(), SAFE));
        }
        to_cable(&pc, &mut switch, 4_000);
        assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
    }
}

#[test]
fn a_device_that_rounds_the_volume_is_not_mistaken_for_the_user() {
    let pc = Shared::new();
    pc.edit(|pc| {
        pc.step = 1.5;
        pc.settings.fallback_gain = 0.09;
    });
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);
    to_cable(&pc, &mut switch, 1_000);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_lowered_volume_is_never_saved_as_the_original() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    // Cai de novo antes de o volume voltar, cada vez com um alvo menor.
    for (round, gain) in [0.1, 0.05, 0.01].into_iter().enumerate() {
        pc.edit(|pc| pc.settings.fallback_gain = gain);
        to_speakers(&pc, &mut switch);
        to_cable(&pc, &mut switch, 1_000 * round as u64);
    }
    assert_eq!(pc.volume_of(SPEAKERS), -40.0);
    to_cable(&pc, &mut switch, 10_000);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_guardian_killed_at_any_point_of_the_fallback_loses_nothing() {
    for broken in [
        Break::SetVolume,
        Break::SetDefault(Role::Console),
        Break::SetDefault(Role::Communications),
    ] {
        let pc = Shared::new();
        let mut first = on_cable(&pc);
        pc.edit(|pc| pc.broken = Some(broken));
        let settings = pc.0.borrow().settings.clone();
        assert!(first.to_speakers(&settings).is_err());
        drop(first);

        pc.edit(|pc| pc.broken = None);
        let mut second = switch(&pc);
        to_speakers(&pc, &mut second);
        assert_eq!(pc.defaults(), [SPEAKERS; 3], "{broken:?}");
        assert_eq!(pc.volume_of(SPEAKERS), SAFE);
        to_cable(&pc, &mut second, 1_000);
        to_cable(&pc, &mut second, 2_000);
        assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
    }
}

#[test]
fn after_a_power_cut_the_boot_leaves_the_cable_and_later_restores_the_volume() {
    // A energia caiu com o cabo como saída padrão e o volume ainda por devolver.
    let pc = Shared::new();
    let mut before = on_cable(&pc);
    to_speakers(&pc, &mut before);
    to_cable(&pc, &mut before, 1_000);
    drop(before);
    assert_eq!(pc.defaults(), [CABLE; 3]);
    assert_eq!(pc.0.borrow().disk.volumes.len(), 1);

    let mut after = switch(&pc);
    to_speakers(&pc, &mut after);
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(pc.volume_of(SPEAKERS), SAFE);
    to_cable(&pc, &mut after, 1_000);
    to_cable(&pc, &mut after, 2_000);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_power_cut_that_undoes_the_lowering_still_ends_safe() {
    // O registro chegou ao disco, mas o volume baixado não.
    let pc = Shared::new();
    let mut before = on_cable(&pc);
    to_speakers(&pc, &mut before);
    pc.choose_default(CABLE);
    pc.edit(|pc| pc.volumes.insert(SPEAKERS.into(), NORMAL));

    let mut after = switch(&pc);
    to_speakers(&pc, &mut after);
    assert_eq!(pc.volume_of(SPEAKERS), SAFE);
    assert_eq!(pc.0.borrow().disk.volumes[0].original, NORMAL);
}

#[test]
fn a_power_cut_that_loses_the_settings_still_leaves_the_cable() {
    let pc = Shared::new();
    drop(on_cable(&pc));
    pc.edit(|pc| {
        pc.settings.manage_default_device = false;
        pc.settings.sink = None;
        pc.settings.monitor = None;
    });
    to_speakers(&pc, &mut switch(&pc));
    assert_eq!(pc.defaults(), [SPEAKERS; 3], "volta para a saída anterior ao cabo");
    assert_eq!(pc.volume_of(SPEAKERS), SAFE);
}

#[test]
fn without_a_record_the_configured_cable_is_still_left_at_boot() {
    let pc = Shared::new();
    pc.choose_default(CABLE);
    to_speakers(&pc, &mut switch(&pc));
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
}

#[test]
fn without_permission_nothing_changes() {
    for chosen in [CABLE, SPEAKERS] {
        let pc = Shared::new();
        pc.choose_default(chosen);
        pc.edit(|pc| pc.settings.manage_default_device = false);
        let mut switch = switch(&pc);
        to_speakers(&pc, &mut switch);
        to_cable(&pc, &mut switch, 0);
        to_cable(&pc, &mut switch, 1_000);
        assert_eq!(pc.take_calls(), []);
    }
}

#[test]
fn turning_the_permission_off_gives_the_sound_back_only_once() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| pc.settings.manage_default_device = false);
    to_cable(&pc, &mut switch, 1_000);
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(pc.volume_of(SPEAKERS), SAFE);

    pc.choose_default(CABLE);
    to_cable(&pc, &mut switch, 2_000);
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), [CABLE; 3]);
}

#[test]
fn turning_the_permission_on_takes_over_from_any_output() {
    let pc = Shared::new();
    pc.choose_default(HEADSET);
    let mut switch = on_cable(&pc);

    pc.choose_default(HEADSET);
    pc.edit(|pc| pc.settings.manage_default_device = false);
    to_cable(&pc, &mut switch, 1_000);
    assert_eq!(pc.defaults(), [HEADSET; 3]);

    pc.edit(|pc| pc.settings.manage_default_device = true);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.defaults(), [CABLE; 3], "ligar de novo vale como nova autorização");
}

#[test]
fn another_output_chosen_by_the_user_is_respected() {
    let pc = Shared::new();
    drop(on_cable(&pc));
    pc.choose_default(HEADSET);
    let mut switch = switch(&pc);
    to_cable(&pc, &mut switch, 0);
    assert_eq!(pc.defaults(), [HEADSET; 3], "vale também depois de reabrir");

    pc.choose_default(SPEAKERS);
    to_cable(&pc, &mut switch, 1_000);
    assert_eq!(pc.defaults(), [CABLE; 3]);

    for chosen in [HEADSET, SPEAKERS] {
        pc.choose_default(chosen);
        pc.take_calls();
        to_cable(&pc, &mut switch, 2_000);
        to_speakers(&pc, &mut switch);
        assert_eq!(pc.defaults(), [chosen; 3]);
        assert_eq!(pc.volume_of(chosen), NORMAL);
        pc.choose_default(SPEAKERS);
        to_cable(&pc, &mut switch, 3_000);
    }
}

#[test]
fn only_the_roles_still_on_the_cable_move() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| pc.defaults[2].1 = Some(HEADSET.into()));
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), [SPEAKERS, SPEAKERS, HEADSET]);
}

#[test]
fn without_the_monitor_another_physical_output_is_used_and_released_later() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.unplug(SPEAKERS);
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), [HEADSET; 3]);
    assert_eq!(pc.volume_of(HEADSET), SAFE);

    pc.plug(SPEAKERS);
    to_cable(&pc, &mut switch, 1_000);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.defaults(), [CABLE; 3]);
    assert_eq!(pc.volume_of(HEADSET), NORMAL);
}

#[test]
fn a_cable_is_never_the_fallback() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| {
        pc.outputs.retain(|output| output.kind == OutputKind::Virtual);
        pc.settings.other_cables = vec![SONAR.into()];
    });
    let settings = pc.0.borrow().settings.clone();
    assert!(switch.to_speakers(&settings).is_err());
    assert_eq!(pc.defaults(), [CABLE; 3]);

    pc.plug(SPEAKERS);
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
}

#[test]
fn an_unplugged_device_gets_its_volume_back_when_it_returns() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    to_speakers(&pc, &mut switch);
    to_cable(&pc, &mut switch, 1_000);
    pc.unplug(SPEAKERS);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.0.borrow().disk.volumes.len(), 1);
    pc.plug(SPEAKERS);
    to_cable(&pc, &mut switch, 3_000);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn a_volume_that_does_not_go_down_never_gets_the_sound() {
    for broken in [Break::SetVolume, Break::IgnoreVolume] {
        let pc = Shared::new();
        let mut switch = on_cable(&pc);
        pc.edit(|pc| pc.broken = Some(broken));
        let settings = pc.0.borrow().settings.clone();
        assert!(switch.to_speakers(&settings).is_err());
        assert_eq!(pc.defaults(), [CABLE; 3]);
    }
}

#[test]
fn a_full_disk_does_not_stop_the_fallback_or_the_restore() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| pc.broken = Some(Break::Disk));
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
    to_cable(&pc, &mut switch, 1_000);
    to_cable(&pc, &mut switch, 2_000);
    assert_eq!(pc.volume_of(SPEAKERS), NORMAL);
}

#[test]
fn changing_the_cable_moves_the_sound_to_the_new_one() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| pc.settings.sink = Some(SONAR.into()));
    // SONAR serve de segundo cabo; o PC de mentira só reconhece CABLE como inofensivo.
    pc.edit(|pc| pc.volumes.insert(SONAR.into(), -60.0));
    to_cable(&pc, &mut switch, 1_000);
    assert_eq!(pc.defaults(), [SONAR; 3]);
    assert_eq!(pc.0.borrow().disk.held_cables, [SONAR]);
}

#[test]
fn an_inactive_cable_is_not_used() {
    let pc = Shared::new();
    pc.unplug(CABLE);
    let settings = pc.0.borrow().settings.clone();
    assert!(switch(&pc).to_cable(&settings, Duration::ZERO).is_err());
    assert_eq!(pc.defaults(), [SPEAKERS; 3]);
    assert_eq!(pc.0.borrow().disk, Record::default());
}

#[test]
fn a_device_that_cannot_get_quiet_is_the_last_choice() {
    let pc = Shared::new();
    let mut switch = on_cable(&pc);
    pc.edit(|pc| {
        pc.shallow.push(HEADSET.into());
        pc.settings.monitor = None;
        pc.outputs.retain(|output| output.id != SPEAKERS);
    });
    pc.plug("other");
    pc.edit(|pc| pc.volumes.insert("other".into(), NORMAL));
    to_speakers(&pc, &mut switch);
    assert_eq!(pc.defaults(), ["other"; 3]);
    assert_eq!(pc.volume_of("other"), SAFE);
}
