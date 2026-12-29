use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    Behavior, Channel, ChannelId, ChannelKind, DeviceId, DeviceRole, Level, MicrophoneProcessing,
    Mix, MixLevels, MixerState, OverlaySettings, MASTER,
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
    #[error("nome de canal vazio")]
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
const GATE_RANGE_DB: RangeInclusive<f32> = -90.0..=0.0;

impl MixerState {
    /// Aplica o comando por inteiro ou não muda nada.
    pub fn apply(&mut self, command: Command) -> Result<Option<LevelFeedback>, CommandError> {
        match command {
            Command::SetVolume { target, mix, volume } => {
                self.change_levels(&target, mix, |level| level.set_volume(volume)).map(Some)
            }
            Command::AdjustVolume { target, mix, delta } => self
                .change_levels(&target, mix, |level| level.set_volume(level.volume() + delta))
                .map(Some),
            Command::SetMuted { target, mix, muted } => {
                self.change_levels(&target, mix, |level| level.muted = muted).map(Some)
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
            Command::SetDevice { role: DeviceRole::Monitor, device } => self.set_monitor(device),
            Command::SetDevice { role, device } => self.devices.set(role, device),
            Command::SetMicrophoneProcessing { mut settings } => {
                settings.gate_threshold_db = within(settings.gate_threshold_db, GATE_RANGE_DB)?;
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
            | Command::ToggleMuted { .. } => unreachable!("níveis são tratados em apply"),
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
            mixes: mixes.to_vec(),
            volume: shown.volume(),
            muted: shown.muted,
        })
    }

    /// Em que mixagens a alternância age e se ela silencia ou devolve o som.
    fn toggled(
        &mut self,
        target: &str,
        mix: MixSelection,
    ) -> Result<(MixSelection, bool), CommandError> {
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

    fn free_channel_id(&self) -> ChannelId {
        (1..)
            .map(|number| format!("channel-{number}"))
            .find(|id| self.channel(id).is_none())
            .expect("sempre há um número livre")
    }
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
