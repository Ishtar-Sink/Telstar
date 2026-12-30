//! Quem toca em que canal, com que ganho. Fica do lado de fora da linha de áudio, que só lê os
//! atômicos de [`SourceControl`].

use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        Arc, Mutex, MutexGuard, PoisonError,
    },
};

use telstar_core::{
    Bands, Channel, DeviceId, DeviceRole, Devices, LevelPeak, Meters, Mix, MixerState, BAND_COUNT,
};

use crate::{
    atomic::{AtomicF32, PeakMeter},
    dsp::equalizer::Tuning,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Output {
    Monitor,
    Stream,
    VirtualMicrophone,
}

impl Output {
    pub const ALL: [Self; 3] = [Self::Monitor, Self::Stream, Self::VirtualMicrophone];

    pub fn role(self) -> DeviceRole {
        match self {
            Self::Monitor => DeviceRole::Monitor,
            Self::Stream => DeviceRole::Stream,
            Self::VirtualMicrophone => DeviceRole::VirtualMicrophone,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceKind {
    /// Nome do executável, em minúsculas.
    Application(String),
    Microphone,
    /// A gravação do teste do microfone, que só o usuário ouve.
    MicrophoneTest,
}

impl SourceKind {
    pub fn outputs(&self) -> &'static [Output] {
        match self {
            Self::Application(_) => &[Output::Monitor, Output::Stream],
            Self::Microphone => &Output::ALL,
            Self::MicrophoneTest => &[Output::Monitor],
        }
    }

    fn channel<'a>(&self, state: &'a MixerState) -> Option<&'a Channel> {
        match self {
            Self::Application(executable) => state
                .channel(state.channel_for(executable))
                .or_else(|| state.channel(&state.default_channel)),
            Self::Microphone | Self::MicrophoneTest => state.microphone_channel(),
        }
    }

    /// Volume próprio do programa. As outras fontes só têm o do canal.
    fn own_gain(&self, state: &MixerState) -> f32 {
        match self {
            Self::Application(executable) => state.application_level(executable).gain(),
            Self::Microphone | Self::MicrophoneTest => 1.0,
        }
    }

    fn gain(&self, state: &MixerState, output: Output) -> f32 {
        let mix_gain = |mix| {
            let channel = self.channel(state).map_or(0.0, |channel| state.gain(channel, mix));
            channel * self.own_gain(state)
        };
        match (output, self) {
            // Quem testa quer ouvir mesmo com o próprio microfone mudo nas caixas.
            (Output::Monitor, Self::MicrophoneTest) => state.master.get(Mix::Monitor).gain(),
            (_, Self::MicrophoneTest) => 0.0,
            (Output::Monitor, _) => mix_gain(Mix::Monitor),
            (Output::Stream, _) => mix_gain(Mix::Stream),
            (Output::VirtualMicrophone, Self::Microphone) => state.virtual_microphone_gain(),
            (Output::VirtualMicrophone, Self::Application(_)) => 0.0,
        }
    }

    /// Quanto da fonte aparece na barra de um canal. Sem o geral: com ele baixo ou mudo, a barra
    /// continua mostrando que há som.
    fn meter_gain(&self, channel: &Channel, mix: Mix) -> f32 {
        match (self, mix) {
            (Self::MicrophoneTest, Mix::Monitor) => 1.0,
            (Self::MicrophoneTest, Mix::Stream) => 0.0,
            _ => channel.levels.get(mix).gain(),
        }
    }
}

/// O que a linha de áudio e o resto do motor dividem sobre uma fonte.
#[derive(Debug, Default)]
pub struct SourceControl {
    gains: [AtomicF32; 3],
    equalizer: [AtomicF32; BAND_COUNT],
    equalizer_headroom: AtomicF32,
    leveling: AtomicF32,
    surround: AtomicBool,
    peaks: [PeakMeter; 3],
    capture_gaps: AtomicU32,
}

impl SourceControl {
    pub fn gain(&self, output: Output) -> f32 {
        self.gains[output as usize].load()
    }

    pub fn set_gain(&self, output: Output, gain: f32) {
        self.gains[output as usize].store(gain);
    }

    pub fn equalizer(&self) -> Tuning {
        Tuning {
            gains: std::array::from_fn(|band| self.equalizer[band].load()),
            headroom: self.equalizer_headroom.load(),
        }
    }

    /// Força do nivelador, de 0 a 1.
    pub fn leveling(&self) -> f32 {
        self.leveling.load()
    }

    /// O usuário quer o som em volta e está de fone.
    pub fn surround(&self) -> bool {
        self.surround.load(Relaxed)
    }

    fn set_equalizer(&self, bands: &Bands) {
        let Tuning { gains, headroom } = Tuning::new(bands);
        self.equalizer.iter().zip(gains).for_each(|(slot, gain)| slot.store(gain));
        self.equalizer_headroom.store(headroom);
    }

    /// O Windows avisou que perdeu som desta fonte antes de entregá-lo.
    pub fn record_capture_gap(&self) {
        self.capture_gaps.fetch_add(1, Relaxed);
    }

    pub fn capture_gaps(&self) -> u32 {
        self.capture_gaps.load(Relaxed)
    }

    /// Pico antes de qualquer volume.
    pub fn peak(&self, output: Output) -> &PeakMeter {
        &self.peaks[output as usize]
    }
}

#[derive(Default)]
struct Table {
    state: MixerState,
    sources: Vec<(SourceKind, Arc<SourceControl>)>,
    /// Por onde o usuário ouve de fato. Durante uma troca, ainda não é a saída escolhida.
    playing_monitor: Option<DeviceId>,
    /// O que o sistema informa sobre ela; a escolha do usuário vale mais.
    is_headphones: bool,
}

impl Table {
    fn update_gains(&self, kind: &SourceKind, control: &SourceControl) {
        if let Some(channel) = kind.channel(&self.state) {
            control.set_equalizer(&channel.equalizer.bands);
            control.leveling.store(channel.leveling);
            control.surround.store(channel.surround && self.uses_headphones(), Relaxed);
        }
        let is_switching = self.playing_monitor != self.state.devices.monitor;
        for output in Output::ALL {
            let mut gain = kind.gain(&self.state, output);
            if is_switching && output == Output::Monitor {
                // O volume da saída nova não pode estourar na antiga.
                gain = gain.min(control.gain(output));
            }
            control.set_gain(output, gain);
        }
    }

    fn uses_headphones(&self) -> bool {
        let Some(device) = &self.playing_monitor else { return false };
        self.state.headphones.get(device).copied().unwrap_or(self.is_headphones)
    }

    fn update_all_gains(&self) {
        self.sources.iter().for_each(|(kind, control)| self.update_gains(kind, control));
    }
}

/// Trocar um programa de canal só troca os ganhos dele; a captura nem fica sabendo.
#[derive(Default)]
pub struct Routing {
    table: Mutex<Table>,
    masters: [Arc<PeakMeter>; 3],
}

impl Routing {
    /// Devolve `true` se a escolha de dispositivos mudou.
    pub fn apply(&self, state: &MixerState) -> bool {
        let mut table = self.table();
        let devices_changed = table.state.active_devices() != state.active_devices();
        table.state = state.clone();
        table.update_all_gains();
        devices_changed
    }

    /// O usuário vai começar a ouvir por `device`: se é o escolhido, os ganhos valem por inteiro.
    pub fn start_monitor(&self, device: &DeviceId, is_headphones: bool) {
        let mut table = self.table();
        table.playing_monitor = Some(device.clone());
        table.is_headphones = is_headphones;
        table.update_all_gains();
    }

    pub fn devices(&self) -> Devices {
        self.table().state.active_devices()
    }

    /// O usuário escuta o próprio microfone.
    pub fn is_microphone_monitored(&self) -> bool {
        SourceKind::Microphone.gain(&self.table().state, Output::Monitor) > 0.0
    }

    pub fn add_source(&self, kind: SourceKind) -> Arc<SourceControl> {
        let control = Arc::new(SourceControl::default());
        let mut table = self.table();
        table.update_gains(&kind, &control);
        table.sources.push((kind, control.clone()));
        control
    }

    pub fn remove_source(&self, control: &Arc<SourceControl>) {
        self.table().sources.retain(|(_, other)| !Arc::ptr_eq(other, control));
    }

    pub fn master_meter(&self, output: Output) -> Arc<PeakMeter> {
        self.masters[output as usize].clone()
    }

    /// Picos desde a leitura anterior. Um canal com vários programas mostra o mais alto deles, e um
    /// programa com vários processos também.
    pub fn take_meters(&self) -> Meters {
        let table = self.table();
        let state = &table.state;
        let silent = |channel: &Channel| (channel.id.clone(), LevelPeak::default());
        let mut channels: BTreeMap<_, _> = state.channels.iter().map(silent).collect();
        let mut applications = BTreeMap::new();
        for (kind, control) in &table.sources {
            let own_gain = kind.own_gain(state);
            let monitor = control.peak(Output::Monitor).take() * own_gain;
            let mut stream = control.peak(Output::Stream).take() * own_gain;
            if !state.streamer_mode {
                // A saída da Live está fechada. O pico é antes do volume, o mesmo em toda saída.
                stream = monitor;
            }
            if let SourceKind::Application(executable) = kind {
                let peak: &mut f32 = applications.entry(executable.clone()).or_default();
                *peak = peak.max(monitor).max(stream);
            }
            if let Some(channel) = kind.channel(state) {
                let shown = channels.entry(channel.id.clone()).or_default();
                let gain = |mix| kind.meter_gain(channel, mix);
                shown.monitor = shown.monitor.max(monitor * gain(Mix::Monitor));
                shown.stream = shown.stream.max(stream * gain(Mix::Stream));
            }
        }
        let master = LevelPeak {
            monitor: self.masters[Output::Monitor as usize].take(),
            stream: self.masters[Output::Stream as usize].take(),
        };
        Meters { master, channels, applications }
    }

    fn table(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use telstar_core::{Command, MixSelection, MASTER};

    use super::*;

    fn application(name: &str) -> SourceKind {
        SourceKind::Application(name.into())
    }

    fn set_volume(state: &mut MixerState, target: &str, volume: f32) {
        let command = Command::SetVolume { target: target.into(), mix: MixSelection::Both, volume };
        state.apply(command).unwrap();
    }

    #[test]
    fn the_volume_of_the_new_monitor_never_plays_on_the_old_one() {
        let listen_on = |state: &mut MixerState, device: &str| {
            let device = Some(device.into());
            state.apply(Command::SetDevice { role: DeviceRole::Monitor, device }).unwrap();
        };
        let routing = Routing::default();
        let mut state = MixerState::default();
        listen_on(&mut state, "headset");
        set_volume(&mut state, MASTER, 1.0);
        listen_on(&mut state, "speakers");
        routing.apply(&state);
        routing.start_monitor(&"speakers".into(), false);
        let control = routing.add_source(application("game.exe"));
        let quiet = control.gain(Output::Monitor);

        listen_on(&mut state, "headset");
        routing.apply(&state);
        assert_eq!(control.gain(Output::Monitor), quiet);
        routing.start_monitor(&"speakers".into(), false);
        assert_eq!(control.gain(Output::Monitor), quiet, "a saída antiga reabriu");
        routing.start_monitor(&"headset".into(), false);
        assert!(control.gain(Output::Monitor) > quiet);

        listen_on(&mut state, "speakers");
        routing.apply(&state);
        assert_eq!(control.gain(Output::Monitor), quiet, "baixar vale na hora");

        listen_on(&mut state, "headset");
        set_volume(&mut state, MASTER, 0.9);
        routing.apply(&state);
        assert!(control.gain(Output::Monitor) > quiet, "voltar antes da troca não trava o volume");
    }

    #[test]
    fn without_streamer_mode_the_live_cable_is_free_and_the_own_voice_is_not_heard() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        state.devices.stream = Some("cable-a".into());
        let target = "mic".into();
        let hear_myself = Command::SetMuted { target, mix: MixSelection::Monitor, muted: false };
        state.apply(hear_myself).unwrap();
        routing.apply(&state);
        let microphone = routing.add_source(SourceKind::Microphone);
        assert!(routing.is_microphone_monitored());

        state.apply(Command::SetStreamerMode { enabled: false }).unwrap();
        assert!(routing.apply(&state), "o cabo da Live fecha na hora");
        assert_eq!(routing.devices().stream, None);
        assert!(!routing.is_microphone_monitored());
        assert_eq!(microphone.gain(Output::VirtualMicrophone), 1.0);
        microphone.peak(Output::Monitor).record(0.5);
        assert_eq!(routing.take_meters().channels["mic"].stream, 0.5);

        state.apply(Command::SetStreamerMode { enabled: true }).unwrap();
        assert!(routing.apply(&state));
        assert_eq!(routing.devices().stream.as_deref(), Some("cable-a"));
    }

    #[test]
    fn a_source_uses_the_sound_settings_of_its_channel() {
        let routing = Routing::default();
        let control = routing.add_source(application("game.exe"));
        let mut state = MixerState::default();
        let (channel, bands) = ("aux".into(), [3.0; BAND_COUNT]);
        state.apply(Command::SetEqualizerBands { channel, bands }).unwrap();
        state.apply(Command::SetLeveling { channel: "aux".into(), strength: 0.6 }).unwrap();
        routing.apply(&state);
        assert_eq!(control.equalizer(), Tuning::new(&bands));
        assert_eq!(control.leveling(), 0.6);

        let (executable, channel) = ("game.exe".into(), Some("game".into()));
        state.apply(Command::RouteApplication { executable, channel }).unwrap();
        routing.apply(&state);
        assert_eq!(control.equalizer(), Tuning::default());
        assert_eq!(control.leveling(), 0.0);
    }

    #[test]
    fn surround_follows_the_channel_and_the_output_in_use() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        let (executable, channel) = ("game.exe".into(), Some("game".into()));
        state.apply(Command::RouteApplication { executable, channel }).unwrap();
        state.apply(Command::SetSurround { channel: "game".into(), enabled: true }).unwrap();
        routing.apply(&state);
        let game = routing.add_source(application("game.exe"));
        let music = routing.add_source(application("spotify.exe"));
        assert!(!game.surround(), "ainda sem saída");

        routing.start_monitor(&"headset".into(), true);
        assert_eq!((game.surround(), music.surround()), (true, false));
        routing.start_monitor(&"speakers".into(), false);
        assert!(!game.surround());

        let device = "speakers".into();
        state.apply(Command::SetHeadphones { device, enabled: true }).unwrap();
        routing.apply(&state);
        assert!(game.surround(), "a escolha do usuário vale mais que a do sistema");
    }

    #[test]
    fn a_running_source_follows_its_new_channel() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, MASTER, 1.0);
        set_volume(&mut state, "aux", 1.0);
        set_volume(&mut state, "media", 0.5);
        routing.apply(&state);
        let control = routing.add_source(application("zen.exe"));
        assert_eq!(control.gain(Output::Monitor), 1.0);

        let route = Command::RouteApplication {
            executable: "zen.exe".into(),
            channel: Some("media".into()),
        };
        state.apply(route).unwrap();
        routing.apply(&state);
        assert_eq!(control.gain(Output::Monitor), 0.125);
        assert_eq!(control.gain(Output::VirtualMicrophone), 0.0);
    }

    #[test]
    fn a_route_to_a_missing_channel_falls_back_to_the_default() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        state.routes.insert("zen.exe".into(), "gone".into());
        routing.apply(&state);
        let control = routing.add_source(application("zen.exe"));
        assert!(control.gain(Output::Monitor) > 0.0);
    }

    #[test]
    fn the_virtual_microphone_ignores_the_master() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, MASTER, 0.0);
        routing.apply(&state);
        let control = routing.add_source(SourceKind::Microphone);
        assert_eq!(control.gain(Output::Stream), 0.0);
        assert_eq!(control.gain(Output::VirtualMicrophone), 1.0);
    }

    #[test]
    fn the_channel_meter_ignores_the_master() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, "aux", 0.5);
        let (target, mix) = (MASTER.into(), MixSelection::Both);
        state.apply(Command::SetMuted { target, mix, muted: true }).unwrap();
        routing.apply(&state);
        let control = routing.add_source(application("game.exe"));
        let play = || {
            for output in [Output::Monitor, Output::Stream] {
                assert_eq!(control.gain(output), 0.0);
                control.peak(output).record(0.8);
            }
            routing.take_meters().channels["aux"]
        };
        assert_eq!(play(), LevelPeak { monitor: 0.1, stream: 0.1 });

        let (target, mix) = ("aux".into(), MixSelection::Stream);
        state.apply(Command::SetMuted { target, mix, muted: true }).unwrap();
        routing.apply(&state);
        assert_eq!(play().stream, 0.0, "o mudo do canal zera a barra dele");
    }

    #[test]
    fn the_volume_of_a_program_multiplies_its_channel_in_both_mixes() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, MASTER, 1.0);
        set_volume(&mut state, "aux", 0.5);
        let (executable, volume) = ("game.exe".into(), 0.5);
        state.apply(Command::SetApplicationVolume { executable, volume }).unwrap();
        routing.apply(&state);
        let quiet = routing.add_source(application("game.exe"));
        let other = routing.add_source(application("zen.exe"));
        for output in [Output::Monitor, Output::Stream] {
            assert_eq!((quiet.gain(output), other.gain(output)), (0.015625, 0.125));
        }

        quiet.peak(Output::Monitor).record(0.8);
        let meters = routing.take_meters();
        assert_eq!(meters.applications["game.exe"], 0.1, "a barra dele não conta o canal");
        assert_eq!(meters.applications["zen.exe"], 0.0);
        assert_eq!(meters.channels["aux"].monitor, 0.0125);
    }

    #[test]
    fn only_the_user_hears_the_microphone_test() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, MASTER, 1.0);
        set_volume(&mut state, "mic", 0.0);
        routing.apply(&state);
        let control = routing.add_source(SourceKind::MicrophoneTest);
        assert_eq!(Output::ALL.map(|output| control.gain(output)), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn meters_group_sources_by_channel_and_reset_on_read() {
        let routing = Routing::default();
        let mut state = MixerState::default();
        set_volume(&mut state, "aux", 1.0);
        routing.apply(&state);
        let quiet = routing.add_source(application("a.exe"));
        let loud = routing.add_source(application("b.exe"));
        quiet.peak(Output::Stream).record(0.2);
        loud.peak(Output::Stream).record(0.6);
        routing.master_meter(Output::Monitor).record(0.4);

        let meters = routing.take_meters();
        assert_eq!(meters.channels["aux"], LevelPeak { monitor: 0.0, stream: 0.6 });
        assert_eq!(meters.channels["game"], LevelPeak::default());
        assert_eq!(meters.master.monitor, 0.4);
        assert_eq!(routing.take_meters().channels["aux"], LevelPeak::default());

        routing.remove_source(&loud);
        loud.peak(Output::Stream).record(0.6);
        assert_eq!(routing.take_meters().channels["aux"].stream, 0.0);
    }
}
