use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    equalizer::deserialize_bands, Bands, Behavior, Channel, ChannelId, ChannelKind, DeviceId,
    DeviceRole, Equalizer, EqualizerPreset, Level, MicrophoneProcessing, Mix, MixLevels,
    MixerState, OverlaySettings, PresetGroup, PresetId, MASTER, MAX_BAND_DB,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MixSelection {
    Monitor,
    Stream,
    Both,
}

impl MixSelection {
    pub fn mixes(self) -> &'static [Mix] {
        match self {
            Self::Monitor => &[Mix::Monitor],
            Self::Stream => &[Mix::Stream],
            Self::Both => &Mix::ALL,
        }
    }
}

/// Toda mudança de estado passa por aqui, venha da interface, da API local ou do controlador.
/// `target` é o ID de um canal ou `master`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Command {
    /// Desligado, os comandos em `both` agem só na mixagem que resta, e os da outra são recusados.
    SetStreamerMode {
        enabled: bool,
    },
    SetVolume {
        target: String,
        mix: MixSelection,
        volume: f32,
    },
    AdjustVolume {
        target: String,
        mix: MixSelection,
        delta: f32,
    },
    SetMuted {
        target: String,
        mix: MixSelection,
        muted: bool,
    },
    ToggleMuted {
        target: String,
        mix: MixSelection,
    },
    /// Os comandos de volume pulam a mixagem bloqueada e são recusados se não sobrar nenhuma.
    SetVolumeLocked {
        target: String,
        mix: MixSelection,
        locked: bool,
    },
    AddChannel {
        name: String,
        color: String,
    },
    UpdateChannel {
        id: ChannelId,
        name: Option<String>,
        color: Option<String>,
    },
    MoveChannel {
        id: ChannelId,
        index: usize,
    },
    RemoveChannel {
        id: ChannelId,
    },
    SetDefaultChannel {
        id: ChannelId,
    },
    /// Sem `channel`, o programa volta para o canal padrão.
    RouteApplication {
        executable: String,
        channel: Option<ChannelId>,
    },
    /// Sem `name`, o programa volta ao nome original.
    RenameApplication {
        executable: String,
        name: Option<String>,
    },
    /// Volume do programa nas duas mixagens, multiplicado pelo do canal dele.
    SetApplicationVolume {
        executable: String,
        volume: f32,
    },
    AdjustApplicationVolume {
        executable: String,
        delta: f32,
    },
    SetApplicationMuted {
        executable: String,
        muted: bool,
    },
    ToggleApplicationMuted {
        executable: String,
    },
    /// Ajuste à mão: o canal deixa de seguir um ajuste salvo.
    SetEqualizerBands {
        channel: ChannelId,
        #[serde(deserialize_with = "deserialize_bands")]
        bands: Bands,
    },
    ApplyEqualizerPreset {
        channel: ChannelId,
        preset: PresetId,
    },
    /// Passa para o ajuste seguinte da lista. Os que não existem mais são pulados.
    CycleEqualizerPreset {
        channel: ChannelId,
        presets: Vec<PresetId>,
    },
    /// Guarda o equalizador atual do canal. Um ajuste do usuário com o mesmo nome é substituído.
    SaveEqualizerPreset {
        channel: ChannelId,
        name: String,
    },
    RemoveEqualizerPreset {
        preset: PresetId,
    },
    /// Aproxima o som baixo do alto em cada programa do canal, de 0 a 1.
    SetLeveling {
        channel: ChannelId,
        strength: f32,
    },
    /// Som em volta do usuário nos programas do canal, quando ele ouve por fone.
    SetSurround {
        channel: ChannelId,
        enabled: bool,
    },
    /// Diz se uma saída é fone, no lugar do que o sistema informa.
    SetHeadphones {
        device: DeviceId,
        enabled: bool,
    },
    SetDevice {
        role: DeviceRole,
        device: Option<DeviceId>,
    },
    SetMicrophoneProcessing {
        settings: MicrophoneProcessing,
    },
    SetOverlay {
        settings: OverlaySettings,
    },
    SetBehavior {
        settings: Behavior,
    },
}

/// O que a sobreposição mostra depois de uma mudança de nível.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelFeedback {
    pub target: String,
    pub label: String,
    pub color: String,
    /// Vazio fora do modo streamer: há um nível só.
    pub mixes: Vec<Mix>,
    pub volume: f32,
    pub muted: bool,
}

#[derive(Debug, Error, PartialEq)]
pub enum CommandError {
    #[error("canal desconhecido: {0}")]
    UnknownChannel(String),
    #[error("o canal {0} não recebe programas")]
    NotAnApplicationChannel(String),
    #[error("o canal {0} não pode ser removido")]
    ProtectedChannel(String),
    #[error("o volume de {0} está bloqueado")]
    LockedVolume(String),
    #[error("esta mixagem só existe no modo streamer")]
    StreamerModeOff,
    #[error("ajuste de equalizador desconhecido: {0}")]
    UnknownPreset(String),
    #[error("nome vazio")]
    EmptyName,
    #[error("cor inválida: {0}")]
    InvalidColor(String),
    #[error("valor numérico inválido")]
    InvalidNumber,
}

const MASTER_LABEL: &str = "Geral";
const MASTER_COLOR: &str = "#a78bfa";
const NEW_CHANNEL_VOLUME: f32 = 0.7;
const SLIDER_RANGE: RangeInclusive<f32> = 0.0..=1.0;
const BAND_RANGE_DB: RangeInclusive<f32> = -MAX_BAND_DB..=MAX_BAND_DB;
const GATE_RANGE_DB: RangeInclusive<f32> = -90.0..=0.0;

impl MixerState {
    /// Aplica o comando por inteiro ou não muda nada.
    pub fn apply(&mut self, command: Command) -> Result<Option<LevelFeedback>, CommandError> {
        match command {
            Command::SetVolume { target, mix, volume } => {
                let mix = self.unlocked(&target, mix)?;
                self.change_levels(&target, mix, |level| level.set_volume(volume)).map(Some)
            }
            Command::AdjustVolume { target, mix, delta } => {
                let mix = self.unlocked(&target, mix)?;
                self.change_levels(&target, mix, |level| level.set_volume(level.volume() + delta))
                    .map(Some)
            }
            Command::SetMuted { target, mix, muted } => {
                let mix = self.available(&target, mix)?;
                self.change_levels(&target, mix, |level| level.muted = muted).map(Some)
            }
            Command::SetApplicationVolume { executable, volume } => {
                Ok(Some(self.change_application(&executable, |level| level.set_volume(volume))))
            }
            Command::AdjustApplicationVolume { executable, delta } => {
                let change = |level: &mut Level| level.set_volume(level.volume() + delta);
                Ok(Some(self.change_application(&executable, change)))
            }
            Command::SetApplicationMuted { executable, muted } => {
                Ok(Some(self.change_application(&executable, |level| level.muted = muted)))
            }
            Command::ToggleApplicationMuted { executable } => {
                Ok(Some(self.change_application(&executable, |level| level.muted = !level.muted)))
            }
            Command::ToggleMuted { target, mix } => {
                let (mix, muted) = self.toggled(&target, mix)?;
                self.change_levels(&target, mix, |level| level.muted = muted).map(Some)
            }
            other => self.apply_settings(other).map(|()| None),
        }
    }

    fn apply_settings(&mut self, command: Command) -> Result<(), CommandError> {
        match command {
            Command::SetStreamerMode { enabled } => self.streamer_mode = enabled,
            Command::AddChannel { name, color } => self.add_channel(&name, color)?,
            Command::UpdateChannel { id, name, color } => self.update_channel(&id, name, color)?,
            Command::MoveChannel { id, index } => {
                let from = self.position(&id)?;
                let channel = self.channels.remove(from);
                self.channels.insert(index.min(self.channels.len()), channel);
            }
            Command::RemoveChannel { id } => self.remove_channel(&id)?,
            Command::SetDefaultChannel { id } => {
                self.require_application_channel(&id)?;
                self.default_channel = id;
            }
            Command::SetVolumeLocked { target, mix, locked } => {
                let mix = self.available(&target, mix)?;
                let levels = self.levels_mut(&target)?;
                for &mix in mix.mixes() {
                    levels.get_mut(mix).locked = locked;
                }
            }
            Command::RenameApplication { executable, name } => {
                let executable = executable.to_lowercase();
                match name {
                    Some(name) => {
                        self.application_names.insert(executable, valid_name(&name)?);
                    }
                    None => {
                        self.application_names.remove(&executable);
                    }
                }
            }
            Command::RouteApplication { executable, channel } => {
                let executable = executable.to_lowercase();
                match channel {
                    Some(id) => {
                        self.require_application_channel(&id)?;
                        self.routes.insert(executable, id);
                    }
                    None => {
                        self.routes.remove(&executable);
                    }
                }
            }
            Command::SetEqualizerBands { channel, mut bands } => {
                let position = self.position(&channel)?;
                for band in &mut bands {
                    *band = within(*band, BAND_RANGE_DB)?;
                }
                self.channels[position].equalizer = Equalizer { preset: None, bands };
            }
            Command::ApplyEqualizerPreset { channel, preset } => {
                self.apply_equalizer_preset(&channel, &preset)?;
            }
            Command::CycleEqualizerPreset { channel, presets } => {
                let next = self.next_equalizer_preset(&channel, &presets)?;
                self.apply_equalizer_preset(&channel, &next)?;
            }
            Command::SaveEqualizerPreset { channel, name } => {
                self.save_equalizer_preset(&channel, &name)?;
            }
            Command::RemoveEqualizerPreset { preset } => self.remove_equalizer_preset(&preset)?,
            Command::SetLeveling { channel, strength } => {
                let position = self.position(&channel)?;
                self.channels[position].leveling = within(strength, SLIDER_RANGE)?;
            }
            Command::SetSurround { channel, enabled } => {
                self.require_application_channel(&channel)?;
                let position = self.position(&channel)?;
                self.channels[position].surround = enabled;
            }
            Command::SetHeadphones { device, enabled } => {
                self.headphones.insert(device, enabled);
            }
            Command::SetDevice { role: DeviceRole::Monitor, device } => self.set_monitor(device),
            Command::SetDevice { role: DeviceRole::Calls, device } => self.set_calls(device),
            Command::SetDevice { role, device } => self.devices.set(role, device),
            Command::SetMicrophoneProcessing { mut settings } => {
                settings.gate_threshold_db = within(settings.gate_threshold_db, GATE_RANGE_DB)?;
                settings.suppression_strength =
                    within(settings.suppression_strength, SLIDER_RANGE)?;
                self.microphone = settings;
            }
            Command::SetOverlay { mut settings } => {
                settings.cue_volume = within(settings.cue_volume, SLIDER_RANGE)?;
                settings.microphone_color = valid_color(settings.microphone_color)?;
                settings.volume_color = settings.volume_color.map(valid_color).transpose()?;
                self.overlay = settings;
            }
            Command::SetBehavior { mut settings } => {
                settings.fallback_volume_limit =
                    within(settings.fallback_volume_limit, SLIDER_RANGE)?;
                self.behavior = settings;
            }
            Command::SetVolume { .. }
            | Command::AdjustVolume { .. }
            | Command::SetMuted { .. }
            | Command::ToggleMuted { .. }
            | Command::SetApplicationVolume { .. }
            | Command::AdjustApplicationVolume { .. }
            | Command::SetApplicationMuted { .. }
            | Command::ToggleApplicationMuted { .. } => {
                unreachable!("níveis são tratados em apply")
            }
        }
        Ok(())
    }

    fn change_levels(
        &mut self,
        target: &str,
        selection: MixSelection,
        change: impl Fn(&mut Level),
    ) -> Result<LevelFeedback, CommandError> {
        let mixes = selection.mixes();
        let levels = self.levels_mut(target)?;
        mixes.iter().for_each(|&mix| change(levels.get_mut(mix)));
        let shown = *levels.get(mixes[0]);
        let (label, color) = match self.channel(target) {
            Some(channel) => (channel.name.clone(), channel.color.clone()),
            None => (MASTER_LABEL.into(), MASTER_COLOR.into()),
        };
        let color = self.overlay.volume_color.clone().unwrap_or(color);
        Ok(LevelFeedback {
            target: target.into(),
            label,
            color,
            mixes: self.shown_mixes(selection),
            volume: shown.volume(),
            muted: shown.muted,
        })
    }

    fn change_application(
        &mut self,
        executable: &str,
        change: impl FnOnce(&mut Level),
    ) -> LevelFeedback {
        let executable = executable.to_lowercase();
        let mut level = self.application_level(&executable);
        change(&mut level);
        if level == Level::FULL {
            self.application_levels.remove(&executable);
        } else {
            self.application_levels.insert(executable.clone(), level);
        }
        let channel = self.channel(self.channel_for(&executable));
        let color = channel.map_or(MASTER_COLOR.into(), |channel| channel.color.clone());
        LevelFeedback {
            label: self.application_label(&executable),
            color: self.overlay.volume_color.clone().unwrap_or(color),
            mixes: self.shown_mixes(MixSelection::Both),
            volume: level.volume(),
            muted: level.muted,
            target: executable,
        }
    }

    /// Em que mixagens a alternância age e se ela silencia ou devolve o som.
    fn toggled(
        &mut self,
        target: &str,
        mix: MixSelection,
    ) -> Result<(MixSelection, bool), CommandError> {
        let mix = self.available(target, mix)?;
        let is_microphone =
            self.channel(target).is_some_and(|channel| channel.kind == ChannelKind::Microphone);
        let levels = self.levels_mut(target)?;
        if is_microphone && mix == MixSelection::Both && levels.stream.muted {
            // Devolver as duas ligaria sem querer o retorno da própria voz no fone.
            return Ok((MixSelection::Stream, false));
        }
        // Com as mixagens em estados diferentes, o primeiro toque silencia as duas.
        let muted = mix.mixes().iter().any(|&mix| !levels.get(mix).muted);
        Ok((mix, muted))
    }

    fn levels_mut(&mut self, target: &str) -> Result<&mut MixLevels, CommandError> {
        if target == MASTER {
            return Ok(&mut self.master);
        }
        let position = self.position(target)?;
        Ok(&mut self.channels[position].levels)
    }

    fn position(&self, id: &str) -> Result<usize, CommandError> {
        self.channels
            .iter()
            .position(|channel| channel.id == id)
            .ok_or_else(|| CommandError::UnknownChannel(id.into()))
    }

    fn shown_mixes(&self, selection: MixSelection) -> Vec<Mix> {
        if self.streamer_mode {
            selection.mixes().to_vec()
        } else {
            Vec::new()
        }
    }

    /// Das mixagens pedidas, as que existem no modo atual.
    fn available(&self, target: &str, mix: MixSelection) -> Result<MixSelection, CommandError> {
        if self.streamer_mode {
            return Ok(mix);
        }
        let kind = self.channel(target).map_or(ChannelKind::Application, |channel| channel.kind);
        let only = match kind.main_mix() {
            Mix::Monitor => MixSelection::Monitor,
            Mix::Stream => MixSelection::Stream,
        };
        if mix == MixSelection::Both || mix == only {
            Ok(only)
        } else {
            Err(CommandError::StreamerModeOff)
        }
    }

    /// Das mixagens pedidas, as que podem mudar de volume.
    fn unlocked(&mut self, target: &str, mix: MixSelection) -> Result<MixSelection, CommandError> {
        let mix = self.available(target, mix)?;
        let levels = *self.levels_mut(target)?;
        let free = match mix {
            MixSelection::Both if levels.monitor.locked => MixSelection::Stream,
            MixSelection::Both if levels.stream.locked => MixSelection::Monitor,
            mix => mix,
        };
        if free.mixes().iter().any(|&mix| levels.get(mix).locked) {
            let name = self.channel(target).map_or(MASTER_LABEL, |channel| &channel.name);
            return Err(CommandError::LockedVolume(name.into()));
        }
        Ok(free)
    }

    fn require_application_channel(&self, id: &str) -> Result<(), CommandError> {
        match self.channels[self.position(id)?].kind {
            ChannelKind::Application => Ok(()),
            ChannelKind::Microphone => Err(CommandError::NotAnApplicationChannel(id.into())),
        }
    }

    fn add_channel(&mut self, name: &str, color: String) -> Result<(), CommandError> {
        let channel = Channel {
            id: self.free_channel_id(),
            name: valid_name(name)?,
            color: valid_color(color)?,
            kind: ChannelKind::Application,
            levels: MixLevels::uniform(NEW_CHANNEL_VOLUME),
            equalizer: Equalizer::default(),
            leveling: 0.0,
            surround: false,
        };
        self.channels.push(channel);
        Ok(())
    }

    fn update_channel(
        &mut self,
        id: &str,
        name: Option<String>,
        color: Option<String>,
    ) -> Result<(), CommandError> {
        let position = self.position(id)?;
        let name = name.map(|name| valid_name(&name)).transpose()?;
        let color = color.map(valid_color).transpose()?;
        let channel = &mut self.channels[position];
        if let Some(name) = name {
            channel.name = name;
        }
        if let Some(color) = color {
            channel.color = color;
        }
        Ok(())
    }

    fn remove_channel(&mut self, id: &str) -> Result<(), CommandError> {
        let position = self.position(id)?;
        let is_microphone = self.channels[position].kind == ChannelKind::Microphone;
        if is_microphone || id == self.default_channel {
            return Err(CommandError::ProtectedChannel(id.into()));
        }
        self.channels.remove(position);
        self.routes.retain(|_, channel| channel != id);
        Ok(())
    }

    fn apply_equalizer_preset(&mut self, channel: &str, preset: &str) -> Result<(), CommandError> {
        let position = self.position(channel)?;
        let preset = self
            .equalizer_preset(preset)
            .ok_or_else(|| CommandError::UnknownPreset(preset.into()))?;
        self.channels[position].equalizer =
            Equalizer { preset: Some(preset.id), bands: preset.bands };
        Ok(())
    }

    /// O seguinte ao atual, dando a volta; fora da lista, o primeiro.
    fn next_equalizer_preset(
        &self,
        channel: &str,
        presets: &[PresetId],
    ) -> Result<PresetId, CommandError> {
        let current = self.channels[self.position(channel)?].equalizer.preset.as_ref();
        let known: Vec<_> =
            presets.iter().filter(|id| self.equalizer_preset(id).is_some()).collect();
        let next = known.iter().position(|id| Some(*id) == current).map_or(0, |index| index + 1);
        known
            .get(next)
            .or(known.first())
            .map(|id| id.to_string())
            .ok_or_else(|| CommandError::UnknownPreset(presets.join(", ")))
    }

    fn save_equalizer_preset(&mut self, channel: &str, name: &str) -> Result<(), CommandError> {
        let position = self.position(channel)?;
        let name = valid_name(name)?;
        let bands = self.channels[position].equalizer.bands;
        let id = match self.equalizer_presets.iter_mut().find(|preset| preset.name == name) {
            Some(preset) => {
                preset.bands = bands;
                preset.id.clone()
            }
            None => {
                let id = free_id("preset", |id| self.equalizer_preset(id).is_some());
                let group = PresetGroup::Custom;
                self.equalizer_presets.push(EqualizerPreset { id: id.clone(), name, group, bands });
                id
            }
        };
        self.channels[position].equalizer.preset = Some(id.clone());
        for equalizer in self.equalizers_using(&id) {
            equalizer.bands = bands;
        }
        Ok(())
    }

    /// Quem usava o ajuste continua com o mesmo som, agora sem nome.
    fn remove_equalizer_preset(&mut self, id: &str) -> Result<(), CommandError> {
        let position = self
            .equalizer_presets
            .iter()
            .position(|preset| preset.id == id)
            .ok_or_else(|| CommandError::UnknownPreset(id.into()))?;
        self.equalizer_presets.remove(position);
        self.equalizers_using(id).for_each(|equalizer| equalizer.preset = None);
        Ok(())
    }

    fn equalizers_using<'a>(&'a mut self, id: &'a str) -> impl Iterator<Item = &'a mut Equalizer> {
        self.channels
            .iter_mut()
            .map(|channel| &mut channel.equalizer)
            .filter(move |equalizer| equalizer.preset.as_deref() == Some(id))
    }

    fn free_channel_id(&self) -> ChannelId {
        free_id("channel", |id| self.channel(id).is_some())
    }
}

fn free_id(prefix: &str, is_taken: impl Fn(&str) -> bool) -> String {
    (1..)
        .map(|number| format!("{prefix}-{number}"))
        .find(|id| !is_taken(id))
        .expect("sempre há um número livre")
}

/// Infinito e NaN são recusados: em JSON eles viram `null`, e o arquivo de estado não abriria mais.
fn within(value: f32, range: RangeInclusive<f32>) -> Result<f32, CommandError> {
    if !value.is_finite() {
        return Err(CommandError::InvalidNumber);
    }
    Ok(value.clamp(*range.start(), *range.end()))
}

fn valid_name(name: &str) -> Result<String, CommandError> {
    match name.trim() {
        "" => Err(CommandError::EmptyName),
        name => Ok(name.into()),
    }
}

fn valid_color(color: String) -> Result<String, CommandError> {
    let is_hex = color.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    if is_hex {
        Ok(color)
    } else {
        Err(CommandError::InvalidColor(color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BAND_COUNT, CALLS};

    fn set_volume(target: &str, mix: MixSelection, volume: f32) -> Command {
        Command::SetVolume { target: target.into(), mix, volume }
    }

    #[test]
    fn raising_a_channel_never_moves_the_master_or_another_channel() {
        let before = MixerState::default();
        let mut state = before.clone();
        state.apply(set_volume("game", MixSelection::Both, 1.0)).unwrap();

        assert_eq!(state.master, before.master);
        assert_eq!(state.channels[1..], before.channels[1..]);
    }

    #[test]
    fn without_streamer_mode_each_control_has_a_single_mix() {
        let before = MixerState::default();
        let mut state = before.clone();
        state.apply(Command::SetStreamerMode { enabled: false }).unwrap();
        let feedback = state.apply(set_volume("game", MixSelection::Both, 0.2)).unwrap().unwrap();
        state.apply(set_volume("mic", MixSelection::Both, 0.3)).unwrap();
        state.apply(set_volume(MASTER, MixSelection::Monitor, 0.4)).unwrap();
        let mute = |mix| Command::ToggleMuted { target: "mic".into(), mix };
        state.apply(mute(MixSelection::Both)).unwrap();

        assert!(feedback.mixes.is_empty());
        for (target, mix) in [
            ("game", MixSelection::Stream),
            (MASTER, MixSelection::Stream),
            ("mic", MixSelection::Monitor),
        ] {
            let refused = state.apply(set_volume(target, mix, 1.0));
            assert_eq!(refused, Err(CommandError::StreamerModeOff), "{target}");
        }

        state.apply(Command::SetStreamerMode { enabled: true }).unwrap();
        let levels = |state: &MixerState, id| state.channel(id).unwrap().levels;
        let (game, microphone) = (levels(&state, "game"), levels(&state, "mic"));
        assert_eq!((game.monitor.volume(), state.master.monitor.volume()), (0.2, 0.4));
        assert_eq!((microphone.stream.volume(), microphone.stream.muted), (0.3, true));
        assert_eq!(game.stream, levels(&before, "game").stream, "a Live volta como estava");
        assert_eq!(microphone.monitor, levels(&before, "mic").monitor);
        assert_eq!(state.master.stream, before.master.stream);
    }

    #[test]
    fn moving_the_master_never_moves_a_channel() {
        let before = MixerState::default();
        let mut state = before.clone();
        state.apply(set_volume(MASTER, MixSelection::Both, 0.1)).unwrap();

        assert_eq!(state.channels, before.channels);
    }

    #[test]
    fn each_monitor_keeps_its_own_volume() {
        let mut state = MixerState::default();
        let listen_on = |state: &mut MixerState, device: Option<&str>| {
            let device = device.map(Into::into);
            state.apply(Command::SetDevice { role: DeviceRole::Monitor, device }).unwrap();
            state.master.monitor.volume()
        };
        assert_eq!(listen_on(&mut state, Some("speakers")), 0.4, "a primeira vez começa baixa");
        state.apply(set_volume(MASTER, MixSelection::Monitor, 0.2)).unwrap();
        assert_eq!(listen_on(&mut state, Some("headset")), 0.2, "nunca sobe sozinho");
        state.apply(set_volume(MASTER, MixSelection::Monitor, 0.9)).unwrap();

        assert_eq!(listen_on(&mut state, Some("speakers")), 0.2);
        assert_eq!(listen_on(&mut state, Some("speakers")), 0.2);
        listen_on(&mut state, None);
        assert_eq!(listen_on(&mut state, Some("headset")), 0.9);
        assert_eq!(state.master.stream, MixerState::default().master.stream);
    }

    #[test]
    fn calls_start_on_the_chat_channel_and_keep_the_chosen_one() {
        let mut state = MixerState::default();
        let set_calls = |state: &mut MixerState, device: Option<&str>| {
            let device = device.map(Into::into);
            state.apply(Command::SetDevice { role: DeviceRole::Calls, device }).unwrap();
        };
        assert_eq!(state.channel_for(CALLS), state.default_channel);
        set_calls(&mut state, Some("cable-b"));
        assert_eq!(state.channel_for(CALLS), "chat");
        assert_eq!(state.devices.get(DeviceRole::Calls).unwrap(), "cable-b");

        let (executable, channel) = (CALLS.into(), Some("media".into()));
        state.apply(Command::RouteApplication { executable, channel }).unwrap();
        set_calls(&mut state, None);
        set_calls(&mut state, Some("cable-b"));
        assert_eq!(state.channel_for(CALLS), "media");
    }

    fn preset_of(state: &MixerState, channel: &str) -> Option<String> {
        state.channel(channel).unwrap().equalizer.preset.clone()
    }

    #[test]
    fn cycling_presets_wraps_around_and_skips_the_missing_ones() {
        let mut state = MixerState::default();
        let mut cycle = |presets: &[&str]| {
            let presets = presets.iter().map(ToString::to_string).collect();
            state.apply(Command::CycleEqualizerPreset { channel: "game".into(), presets })?;
            Ok::<_, CommandError>(preset_of(&state, "game").unwrap())
        };
        let presets = ["footsteps", "gone", "immersive"];
        assert_eq!(cycle(&presets).unwrap(), "footsteps");
        assert_eq!(cycle(&presets).unwrap(), "immersive");
        assert_eq!(cycle(&presets).unwrap(), "footsteps");
        assert!(cycle(&["gone"]).is_err() && cycle(&[]).is_err());
    }

    #[test]
    fn a_saved_preset_can_be_replaced_and_removed() {
        let mut state = MixerState::default();
        let bands = |state: &mut MixerState, gain: f32| {
            let (channel, bands) = ("game".into(), [gain; BAND_COUNT]);
            state.apply(Command::SetEqualizerBands { channel, bands }).map(|_| ())
        };
        let save = Command::SaveEqualizerPreset { channel: "game".into(), name: " Meu ".into() };
        bands(&mut state, 40.0).unwrap();
        assert_eq!(state.channel("game").unwrap().equalizer.bands, [MAX_BAND_DB; BAND_COUNT]);
        assert_eq!(preset_of(&state, "game"), None);
        assert!(bands(&mut state, f32::NAN).is_err());

        state.apply(save.clone()).unwrap();
        let id = preset_of(&state, "game").unwrap();
        let apply = Command::ApplyEqualizerPreset { channel: "media".into(), preset: id.clone() };
        state.apply(apply).unwrap();

        bands(&mut state, 3.0).unwrap();
        state.apply(save).unwrap();
        assert_eq!(state.equalizer_presets.len(), 1);
        assert_eq!(state.channel("media").unwrap().equalizer.bands, [3.0; BAND_COUNT]);

        state.apply(Command::RemoveEqualizerPreset { preset: id }).unwrap();
        assert_eq!(state.channel("media").unwrap().equalizer.bands, [3.0; BAND_COUNT]);
        assert_eq!(preset_of(&state, "media"), None);
        let built_in = Command::RemoveEqualizerPreset { preset: "flat".into() };
        assert!(state.apply(built_in).is_err());
    }

    #[test]
    fn leveling_belongs_to_one_channel_and_stays_in_range() {
        let mut state = MixerState::default();
        let mut set = |strength| {
            state.apply(Command::SetLeveling { channel: "media".into(), strength })?;
            Ok::<_, CommandError>(state.channel("media").unwrap().leveling)
        };
        assert_eq!(set(0.45).unwrap(), 0.45);
        assert_eq!(set(3.0).unwrap(), 1.0);
        assert!(set(f32::NAN).is_err());
        assert_eq!(state.channel("game").unwrap().leveling, 0.0);
    }

    #[test]
    fn surround_is_for_channels_that_receive_programs() {
        let mut state = MixerState::default();
        let surround =
            |channel: &str| Command::SetSurround { channel: channel.into(), enabled: true };
        state.apply(surround("game")).unwrap();
        assert!(state.channel("game").unwrap().surround);
        assert!(!state.channel("media").unwrap().surround);
        assert!(state.apply(surround("mic")).is_err());
    }

    #[test]
    fn mixes_are_independent() {
        let mut state = MixerState::default();
        state.apply(set_volume("game", MixSelection::Stream, 0.2)).unwrap();

        let levels = state.channel("game").unwrap().levels;
        assert_eq!(levels.stream.volume(), 0.2);
        assert_eq!(levels.monitor.volume(), 0.7);
    }

    #[test]
    fn toggling_mixes_in_different_states_mutes_both_first() {
        let mut state = MixerState::default();
        let set =
            Command::SetMuted { target: "game".into(), mix: MixSelection::Stream, muted: true };
        state.apply(set).unwrap();
        let toggle = Command::ToggleMuted { target: "game".into(), mix: MixSelection::Both };

        state.apply(toggle.clone()).unwrap();
        let levels = state.channel("game").unwrap().levels;
        assert!(levels.monitor.muted && levels.stream.muted);

        state.apply(toggle).unwrap();
        let levels = state.channel("game").unwrap().levels;
        assert!(!levels.monitor.muted && !levels.stream.muted);
    }

    #[test]
    fn unmuting_the_microphone_never_returns_the_own_voice_to_the_listener() {
        let mut state = MixerState::default();
        let toggle = Command::ToggleMuted { target: "mic".into(), mix: MixSelection::Both };

        assert!(state.apply(toggle.clone()).unwrap().unwrap().muted);
        assert_eq!(state.virtual_microphone_gain(), 0.0);

        assert!(!state.apply(toggle).unwrap().unwrap().muted);
        let levels = state.microphone_channel().unwrap().levels;
        assert!(levels.monitor.muted && !levels.stream.muted);
    }

    #[test]
    fn settings_reject_infinity_and_stay_inside_their_range() {
        let mut state = MixerState::default();
        let with_threshold = |gate_threshold_db| Command::SetMicrophoneProcessing {
            settings: MicrophoneProcessing { gate_threshold_db, ..Default::default() },
        };

        let before = state.clone();
        assert!(state.apply(with_threshold(f32::INFINITY)).is_err());
        assert!(state.apply(with_threshold(f32::NAN)).is_err());
        assert_eq!(state, before);

        state.apply(with_threshold(40.0)).unwrap();
        assert_eq!(state.microphone.gate_threshold_db, 0.0);
    }

    #[test]
    fn the_overlay_uses_its_own_color_only_when_one_is_chosen() {
        let mut state = MixerState::default();
        let feedback = state.apply(set_volume("game", MixSelection::Both, 0.5)).unwrap().unwrap();
        assert_eq!(feedback.color, state.channel("game").unwrap().color);

        let with_color = |color: &str| Command::SetOverlay {
            settings: OverlaySettings { volume_color: Some(color.into()), ..Default::default() },
        };
        assert!(state.apply(with_color("vermelho")).is_err());
        state.apply(with_color("#e74856")).unwrap();
        let feedback = state.apply(set_volume(MASTER, MixSelection::Both, 0.5)).unwrap().unwrap();
        assert_eq!(feedback.color, "#e74856");
    }

    #[test]
    fn removing_a_channel_sends_its_applications_to_the_default() {
        let mut state = MixerState::default();
        let route = Command::RouteApplication {
            executable: "Zen.exe".into(),
            channel: Some("media".into()),
        };
        state.apply(route).unwrap();
        assert_eq!(state.channel_for("ZEN.EXE"), "media");

        state.apply(Command::RemoveChannel { id: "media".into() }).unwrap();
        assert_eq!(state.channel_for("zen.exe"), "aux");
    }

    #[test]
    fn the_suppression_strength_stays_in_range() {
        let mut state = MixerState::default();
        let with_strength = |suppression_strength| Command::SetMicrophoneProcessing {
            settings: MicrophoneProcessing { suppression_strength, ..Default::default() },
        };
        state.apply(with_strength(1.7)).unwrap();
        assert_eq!(state.microphone.suppression_strength, 1.0);
        assert_eq!(state.apply(with_strength(f32::NAN)), Err(CommandError::InvalidNumber));
    }

    fn lock(state: &mut MixerState, target: &str, mix: MixSelection, locked: bool) {
        state.apply(Command::SetVolumeLocked { target: target.into(), mix, locked }).unwrap();
    }

    #[test]
    fn a_locked_volume_does_not_change_but_can_be_muted() {
        let mix = MixSelection::Both;
        for (target, name) in [("mic", "Microfone"), (MASTER, "Geral")] {
            let mut state = MixerState::default();
            lock(&mut state, target, mix, true);
            let before = state.clone();
            let adjust = Command::AdjustVolume { target: target.into(), mix, delta: -0.1 };
            let refused = Err(CommandError::LockedVolume(name.into()));
            assert_eq!(state.apply(adjust.clone()), refused);
            assert_eq!(state.apply(set_volume(target, mix, 0.1)), refused);
            assert_eq!(state, before);

            state.apply(Command::ToggleMuted { target: target.into(), mix }).unwrap();
            assert!(state.levels_mut(target).unwrap().stream.muted);
            state.apply(set_volume("game", mix, 0.1)).unwrap();
            lock(&mut state, target, mix, false);
            state.apply(adjust).unwrap();
        }
    }

    #[test]
    fn each_mix_is_locked_on_its_own() {
        for (locked, free, free_mix) in [
            (MixSelection::Monitor, MixSelection::Stream, Mix::Stream),
            (MixSelection::Stream, MixSelection::Monitor, Mix::Monitor),
        ] {
            let mut state = MixerState::default();
            lock(&mut state, "game", locked, true);
            assert!(state.apply(set_volume("game", locked, 0.1)).is_err());
            state.apply(set_volume("game", free, 0.2)).unwrap();

            let feedback = state.apply(set_volume("game", MixSelection::Both, 0.3)).unwrap();
            assert_eq!(feedback.unwrap().mixes, [free_mix]);
            let levels = state.channel("game").unwrap().levels;
            assert_eq!(levels.get(free_mix).volume(), 0.3);
            assert_eq!(levels.get(locked.mixes()[0]).volume(), 0.7);
        }
    }

    #[test]
    fn an_application_can_be_renamed_and_restored() {
        let mut state = MixerState::default();
        let mut rename = |name: Option<&str>| {
            let (executable, name) = ("Game.EXE".into(), name.map(Into::into));
            state.apply(Command::RenameApplication { executable, name })?;
            Ok::<_, CommandError>(state.application_names.get("game.exe").cloned())
        };
        assert_eq!(rename(Some(" Meu jogo ")).unwrap().as_deref(), Some("Meu jogo"));
        assert_eq!(rename(Some(" ")), Err(CommandError::EmptyName));
        assert_eq!(rename(None).unwrap(), None);
    }

    #[test]
    fn an_application_keeps_its_own_volume_until_it_is_full_again() {
        let mut state = MixerState::default();
        let channels = state.channels.clone();
        let set_volume =
            |volume| Command::SetApplicationVolume { executable: "Game.EXE".into(), volume };
        let set_muted =
            |muted| Command::SetApplicationMuted { executable: "game.exe".into(), muted };
        assert_eq!(state.application_level("game.exe"), Level::FULL);

        state.apply(set_volume(0.5)).unwrap();
        state.apply(set_muted(true)).unwrap();
        assert_eq!(state.application_level("GAME.exe").volume(), 0.5);
        assert_eq!(state.application_level("game.exe").gain(), 0.0);

        state.apply(set_muted(false)).unwrap();
        state.apply(set_volume(1.0)).unwrap();
        assert!(state.application_levels.is_empty());
        assert_eq!(state.channels, channels);
    }

    #[test]
    fn a_controller_turns_and_mutes_an_application() {
        let mut state = MixerState::default();
        let executable = || "Discord.exe".to_string();
        let turn = |delta| Command::AdjustApplicationVolume { executable: executable(), delta };
        let feedback = state.apply(turn(-0.25)).unwrap().unwrap();
        assert_eq!((feedback.label.as_str(), feedback.volume), ("Discord", 0.75));
        assert_eq!(feedback.color, state.channel("aux").unwrap().color);
        state.apply(turn(-2.0)).unwrap();
        assert_eq!(state.application_level("discord.exe").volume(), 0.0);

        let rename =
            Command::RenameApplication { executable: executable(), name: Some("Voz".into()) };
        state.apply(rename).unwrap();
        let toggle = Command::ToggleApplicationMuted { executable: executable() };
        let feedback = state.apply(toggle.clone()).unwrap().unwrap();
        assert_eq!((feedback.label.as_str(), feedback.muted), ("Voz", true));
        assert!(!state.apply(toggle).unwrap().unwrap().muted);
    }

    #[test]
    fn protected_channels_stay() {
        let mut state = MixerState::default();
        for id in ["mic", "aux"] {
            let result = state.apply(Command::RemoveChannel { id: id.into() });
            assert_eq!(result, Err(CommandError::ProtectedChannel(id.into())));
        }
    }

    #[test]
    fn a_rejected_update_changes_nothing() {
        let mut state = MixerState::default();
        let before = state.clone();
        let update = Command::UpdateChannel {
            id: "game".into(),
            name: Some("Novo".into()),
            color: Some("verde".into()),
        };
        assert!(state.apply(update).is_err());
        assert_eq!(state, before);
    }

    #[test]
    fn commands_use_the_documented_json() {
        let json = r#"{"type":"adjustVolume","target":"master","mix":"both","delta":-0.02}"#;
        let command: Command = serde_json::from_str(json).unwrap();
        assert_eq!(
            command,
            Command::AdjustVolume { target: MASTER.into(), mix: MixSelection::Both, delta: -0.02 }
        );
    }
}
