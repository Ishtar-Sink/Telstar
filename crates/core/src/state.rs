use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{built_in_presets, Equalizer, EqualizerPreset, Level, MixLevels};

/// Alvo reservado: o controle geral de cada mixagem.
pub const MASTER: &str = "master";

pub type ChannelId = String;
pub type DeviceId = String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mix {
    /// O que o usuário ouve.
    Monitor,
    /// O que a transmissão ouve.
    Stream,
}

impl Mix {
    pub const ALL: [Mix; 2] = [Mix::Monitor, Mix::Stream];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChannelKind {
    Application,
    Microphone,
}

impl ChannelKind {
    /// A única mixagem do canal fora do modo streamer: o que o usuário ouve ou, no microfone, o
    /// que os outros ouvem.
    pub fn main_mix(self) -> Mix {
        match self {
            Self::Application => Mix::Monitor,
            Self::Microphone => Mix::Stream,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: ChannelId,
    pub name: String,
    /// Cor em `#rrggbb`.
    pub color: String,
    pub kind: ChannelKind,
    pub levels: MixLevels,
    #[serde(default)]
    pub equalizer: Equalizer,
    /// Quanto aproximar o som baixo do alto em cada programa: de 0 (nada) a 1 (tudo igual).
    #[serde(default)]
    pub leveling: f32,
    /// Som em volta do usuário, só na saída que é fone e só para programas que tocam em 5.1 ou 7.1.
    #[serde(default)]
    pub surround: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceRole {
    /// Cabo virtual onde os programas tocam; dele o motor captura cada programa.
    Sink,
    /// Caixas ou fone do usuário.
    Monitor,
    /// Cabo virtual que o OBS captura.
    Stream,
    /// Microfone físico.
    Microphone,
    /// Cabo virtual que aparece como microfone para Discord e jogos.
    VirtualMicrophone,
    /// Cabo virtual onde tocam os programas de chamada que o Windows não deixa capturar.
    Calls,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Devices {
    pub sink: Option<DeviceId>,
    pub monitor: Option<DeviceId>,
    pub stream: Option<DeviceId>,
    pub microphone: Option<DeviceId>,
    pub virtual_microphone: Option<DeviceId>,
    pub calls: Option<DeviceId>,
}

impl Devices {
    pub fn get(&self, role: DeviceRole) -> Option<&DeviceId> {
        match role {
            DeviceRole::Sink => self.sink.as_ref(),
            DeviceRole::Monitor => self.monitor.as_ref(),
            DeviceRole::Stream => self.stream.as_ref(),
            DeviceRole::Microphone => self.microphone.as_ref(),
            DeviceRole::VirtualMicrophone => self.virtual_microphone.as_ref(),
            DeviceRole::Calls => self.calls.as_ref(),
        }
    }

    /// Troca só as funções que `other` preenche.
    pub fn adopt(&mut self, other: Devices) {
        let Devices { sink, monitor, stream, microphone, virtual_microphone, calls } = other;
        for (slot, id) in [
            (&mut self.sink, sink),
            (&mut self.monitor, monitor),
            (&mut self.stream, stream),
            (&mut self.microphone, microphone),
            (&mut self.virtual_microphone, virtual_microphone),
            (&mut self.calls, calls),
        ] {
            if id.is_some() {
                *slot = id;
            }
        }
    }

    pub(crate) fn set(&mut self, role: DeviceRole, id: Option<DeviceId>) {
        let slot = match role {
            DeviceRole::Sink => &mut self.sink,
            DeviceRole::Monitor => &mut self.monitor,
            DeviceRole::Stream => &mut self.stream,
            DeviceRole::Microphone => &mut self.microphone,
            DeviceRole::VirtualMicrophone => &mut self.virtual_microphone,
            DeviceRole::Calls => &mut self.calls,
        };
        *slot = id;
    }
}

/// Quem tira o ruído da voz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SuppressionModel {
    /// Gasta pouco e quase não atrasa a voz.
    #[default]
    Light,
    /// Limpa mais, com mais processador e atraso.
    Advanced,
    /// Roda na placa de vídeo, com um componente que o usuário instala à parte.
    Nvidia,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MicrophoneProcessing {
    pub noise_suppression: bool,
    pub suppression_model: SuppressionModel,
    /// De 0 (quase nada) a 1 (tira tudo o que não é voz).
    pub suppression_strength: f32,
    pub gate_enabled: bool,
    /// Abaixo deste nível, em dBFS, o gate fecha.
    pub gate_threshold_db: f32,
}

impl Default for MicrophoneProcessing {
    fn default() -> Self {
        Self {
            noise_suppression: true,
            suppression_model: SuppressionModel::Light,
            suppression_strength: 1.0,
            gate_enabled: false,
            gate_threshold_db: -45.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlaySettings {
    pub volume_enabled: bool,
    pub volume_position: OverlayPosition,
    /// Cor única da barra; sem ela, a barra usa a cor de cada canal.
    pub volume_color: Option<String>,
    pub microphone_enabled: bool,
    pub microphone_position: OverlayPosition,
    pub microphone_color: String,
    pub cue_enabled: bool,
    /// Volume do som de mudo, de 0 a 1.
    pub cue_volume: f32,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            volume_enabled: true,
            volume_position: OverlayPosition::TopRight,
            volume_color: None,
            microphone_enabled: true,
            microphone_position: OverlayPosition::TopRight,
            microphone_color: "#e74856".into(),
            cue_enabled: true,
            cue_volume: 0.6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Behavior {
    /// Autoriza o vigia a trocar a saída padrão do sistema para o cabo e a devolvê-la.
    pub manage_default_device: bool,
    pub start_with_windows: bool,
    /// Teto do volume das caixas quando o som volta para elas sem o motor, de 0 a 1.
    pub fallback_volume_limit: f32,
}

impl Default for Behavior {
    fn default() -> Self {
        Self { manage_default_device: false, start_with_windows: false, fallback_volume_limit: 0.4 }
    }
}

/// Estado completo e persistido do mixer.
///
/// O geral e os canais são valores independentes: mudar um nunca altera o outro. O geral só
/// multiplica o resultado na saída (ver [`MixerState::gain`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MixerState {
    /// Duas mixagens, Você e Live. Desligado, cada canal fica só com a de
    /// [`ChannelKind::main_mix`]; os valores da outra são guardados.
    pub streamer_mode: bool,
    pub master: MixLevels,
    pub channels: Vec<Channel>,
    /// Canal dos programas sem rota própria.
    pub default_channel: ChannelId,
    /// Nome do executável em minúsculas (`discord.exe`) para o canal dele.
    pub routes: BTreeMap<String, ChannelId>,
    /// Nomes dados pelo usuário aos programas, com a mesma chave de `routes`.
    pub application_names: BTreeMap<String, String>,
    /// Volume próprio de cada programa, igual nas duas mixagens e com a mesma chave de `routes`.
    /// Quem está em 100% fica de fora.
    pub application_levels: BTreeMap<String, Level>,
    /// Só os ajustes salvos pelo usuário; os prontos vêm de [`built_in_presets`].
    pub equalizer_presets: Vec<EqualizerPreset>,
    pub devices: Devices,
    /// Volume geral de cada saída já usada para ouvir, menos a atual, que está em `master`.
    pub monitor_volumes: BTreeMap<DeviceId, f32>,
    /// Saídas em que o usuário disse se ouve por fone. Nas outras, vale o que o sistema informa.
    pub headphones: BTreeMap<DeviceId, bool>,
    pub microphone: MicrophoneProcessing,
    pub overlay: OverlaySettings,
    pub behavior: Behavior,
}

/// Chave dos sons do próprio Windows em [`MixerState::routes`]: eles não vêm de um executável.
pub const SYSTEM_SOUNDS: &str = "system-sounds";
const SYSTEM_CHANNEL: &str = "system";
/// Chave da entrada de chamadas em [`MixerState::routes`]: nela, os programas chegam já somados.
pub const CALLS: &str = "calls";
const CHAT_CHANNEL: &str = "chat";
/// Uma caixa pode ser muito mais alta que o fone de antes: a primeira vez nela começa baixa.
const NEW_MONITOR_VOLUME: f32 = 0.4;

impl Default for MixerState {
    fn default() -> Self {
        let application = |id: &str, name: &str, color: &str| Channel {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            kind: ChannelKind::Application,
            levels: MixLevels::uniform(0.7),
            equalizer: Equalizer::default(),
            leveling: 0.0,
            surround: false,
        };
        let mut microphone_levels = MixLevels::uniform(1.0);
        // Ouvir o próprio microfone é opcional, e não a surpresa da primeira abertura.
        microphone_levels.monitor.muted = true;
        let mut system = application(SYSTEM_CHANNEL, "Sistema", "#94a3b8");
        // Avisos do Windows não vazam para a transmissão sem o usuário querer.
        system.levels.stream.muted = true;
        Self {
            streamer_mode: true,
            master: MixLevels { monitor: Level::new(0.7), stream: Level::new(1.0) },
            channels: vec![
                application("game", "Jogo", "#10b981"),
                application(CHAT_CHANNEL, "Chat", "#38bdf8"),
                application("media", "Mídia", "#ec4899"),
                application("aux", "Auxiliar", "#8b5cf6"),
                system,
                Channel {
                    id: "mic".into(),
                    name: "Microfone".into(),
                    color: "#f59e0b".into(),
                    kind: ChannelKind::Microphone,
                    levels: microphone_levels,
                    equalizer: Equalizer::default(),
                    leveling: 0.0,
                    surround: false,
                },
            ],
            default_channel: "aux".into(),
            routes: BTreeMap::from([(SYSTEM_SOUNDS.into(), SYSTEM_CHANNEL.into())]),
            application_names: BTreeMap::new(),
            application_levels: BTreeMap::new(),
            equalizer_presets: Vec::new(),
            devices: Devices::default(),
            monitor_volumes: BTreeMap::new(),
            headphones: BTreeMap::new(),
            microphone: MicrophoneProcessing::default(),
            overlay: OverlaySettings::default(),
            behavior: Behavior::default(),
        }
    }
}

impl MixerState {
    /// Troca a saída que o usuário ouve, cada uma com o próprio volume geral.
    pub(crate) fn set_monitor(&mut self, device: Option<DeviceId>) {
        if self.devices.monitor == device {
            return;
        }
        let level = &mut self.master.monitor;
        if let Some(previous) = self.devices.monitor.take() {
            self.monitor_volumes.insert(previous, level.volume());
        }
        if let Some(device) = &device {
            let known = self.monitor_volumes.remove(device);
            level.set_volume(known.unwrap_or(level.volume().min(NEW_MONITOR_VOLUME)));
        }
        self.devices.monitor = device;
    }

    /// Escolhe o cabo das chamadas. Na primeira vez, elas começam no canal Chat, se ele existe.
    pub(crate) fn set_calls(&mut self, device: Option<DeviceId>) {
        if device.is_some() && self.channel(CHAT_CHANNEL).is_some() {
            self.routes.entry(CALLS.into()).or_insert_with(|| CHAT_CHANNEL.into());
        }
        self.devices.calls = device;
    }

    /// Os dispositivos em uso: fora do modo streamer, o cabo da Live fica livre.
    pub fn active_devices(&self) -> Devices {
        let mut devices = self.devices.clone();
        if !self.streamer_mode {
            devices.stream = None;
        }
        devices
    }

    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.channels.iter().find(|channel| channel.id == id)
    }

    /// Procura entre os ajustes prontos e os do usuário.
    pub fn equalizer_preset(&self, id: &str) -> Option<EqualizerPreset> {
        let own = self.equalizer_presets.iter().cloned();
        built_in_presets().into_iter().chain(own).find(|preset| preset.id == id)
    }

    pub fn microphone_channel(&self) -> Option<&Channel> {
        self.channels.iter().find(|channel| channel.kind == ChannelKind::Microphone)
    }

    /// Canal em que um programa toca: a rota dele ou o canal padrão.
    pub fn channel_for(&self, executable: &str) -> &str {
        self.routes.get(&executable.to_lowercase()).unwrap_or(&self.default_channel)
    }

    /// Volume próprio de um programa, que multiplica o do canal dele.
    pub fn application_level(&self, executable: &str) -> Level {
        self.application_levels.get(&executable.to_lowercase()).copied().unwrap_or(Level::FULL)
    }

    /// Nome dado pelo usuário ou, sem ele, o do executável: `Discord` para `discord.exe`.
    pub(crate) fn application_label(&self, executable: &str) -> String {
        if let Some(name) = self.application_names.get(executable) {
            return name.clone();
        }
        if executable == SYSTEM_SOUNDS {
            return "Sons do sistema".into();
        }
        if executable == CALLS {
            return "Chamadas".into();
        }
        let mut letters = executable.strip_suffix(".exe").unwrap_or(executable).chars();
        letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
    }

    /// Ganho final de um canal numa mixagem.
    pub fn gain(&self, channel: &Channel, mix: Mix) -> f32 {
        if !self.streamer_mode && mix != channel.kind.main_mix() {
            return 0.0;
        }
        channel.levels.get(mix).gain() * self.master.get(mix).gain()
    }

    /// Ganho do microfone virtual (Discord e jogos): segue o canal na transmissão, sem o geral.
    /// Assim, mutar o microfone vale para todos, e baixar a live não abaixa a voz no Discord.
    pub fn virtual_microphone_gain(&self) -> f32 {
        self.microphone_channel().map_or(0.0, |channel| channel.levels.stream.gain())
    }

    /// Ganho das caixas quando o som passa a sair direto nelas, sem o motor para atenuá-lo.
    ///
    /// Usa o canal de programas mais alto que o usuário ouvia, limitado pelo teto de segurança.
    pub fn fallback_gain(&self) -> f32 {
        let loudest = self
            .channels
            .iter()
            .filter(|channel| channel.kind == ChannelKind::Application)
            .map(|channel| self.gain(channel, Mix::Monitor))
            .fold(0.0, f32::max);
        loudest.min(Level::new(self.behavior.fallback_volume_limit).gain())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_never_exceeds_the_safety_limit() {
        let mut state = MixerState { master: MixLevels::uniform(1.0), ..MixerState::default() };
        state.channels[0].levels = MixLevels::uniform(1.0);
        assert_eq!(state.fallback_gain(), Level::new(0.4).gain());
    }

    #[test]
    fn fallback_follows_a_quiet_mix() {
        let state = MixerState { master: MixLevels::uniform(0.1), ..MixerState::default() };
        assert!(state.fallback_gain() < Level::new(0.1).gain());
    }

    #[test]
    fn saved_files_from_older_versions_still_load() {
        let state: MixerState =
            serde_json::from_str(r#"{"behavior":{"startWithWindows":true}}"#).unwrap();
        assert!(state.behavior.start_with_windows);
        assert_eq!(state.channels, MixerState::default().channels);
    }
}
