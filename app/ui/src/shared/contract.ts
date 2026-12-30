// Espelho dos tipos de `crates/core`. Uma mudança lá precisa chegar aqui.

/** Chave dos sons do próprio Windows em `routes`: eles não vêm de um executável. */
export const SYSTEM_SOUNDS = 'system-sounds';
/** Nome reservado do som que chega pela entrada de chamadas. */
export const CALLS = 'calls';

export const MASTER = 'master';

export type Mix = 'monitor' | 'stream';
export type MixSelection = Mix | 'both';
export const MIXES: readonly Mix[] = ['monitor', 'stream'];

export interface Level {
  /** Posição do controle, de 0 a 1; não é ganho. */
  volume: number;
  muted: boolean;
  /** Segura o volume; o mudo continua livre. Só vale para os canais e o geral. */
  locked: boolean;
}

export const FULL_LEVEL: Level = { volume: 1, muted: false, locked: false };

export type MixLevels = Record<Mix, Level>;

export type ChannelKind = 'application' | 'microphone';

export interface Channel {
  id: string;
  name: string;
  /** Cor em `#rrggbb`. */
  color: string;
  kind: ChannelKind;
  levels: MixLevels;
  equalizer: Equalizer;
  /** Força do nivelador, de 0 (desligado) a 1. */
  leveling: number;
  /** Som em volta do usuário, para programas em 5.1 ou 7.1 ouvidos em fones. */
  surround: boolean;
}

/** Centro de cada faixa do equalizador, em Hz, a cada terço de oitava. */
export const BAND_FREQUENCIES = [
  20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600,
  2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000,
] as const;
export const MAX_BAND_DB = 12;

export interface Equalizer {
  /** `null` depois de mexer numa faixa à mão. */
  preset: string | null;
  /** Ganho de cada faixa, em dB. */
  bands: number[];
}

export type PresetGroup = 'general' | 'game' | 'music' | 'video' | 'voice' | 'custom';

export interface EqualizerPreset {
  id: string;
  name: string;
  group: PresetGroup;
  bands: number[];
}

export type DeviceRole =
  | 'sink'
  | 'monitor'
  | 'stream'
  | 'microphone'
  | 'virtualMicrophone'
  | 'calls';
export type Devices = Record<DeviceRole, string | null>;

/**
 * `light` é o RNNoise; `advanced` limpa mais, com mais processador e atraso; `nvidia` roda na placa
 * de vídeo, com um componente instalado à parte.
 */
export type SuppressionModel = 'light' | 'advanced' | 'nvidia';

export interface MicrophoneProcessing {
  noiseSuppression: boolean;
  suppressionModel: SuppressionModel;
  /** De 0 a 1. */
  suppressionStrength: number;
  gateEnabled: boolean;
  gateThresholdDb: number;
}

export type MicrophoneTestAction =
  | { type: 'record' }
  /** Com a gravação já tocando, só troca entre a tratada e a original. */
  | { type: 'play'; treated: boolean }
  | { type: 'stop' };

export interface MicrophoneTestStatus {
  phase: 'idle' | 'recording' | 'playing';
  treated: boolean;
  hasRecording: boolean;
  /** Quanto já foi gravado ou tocado, de 0 a 1. */
  progress: number;
  /** Pico da voz desde a última leitura, linear, depois da redução de ruído. */
  voiceLevel: number;
  /** A voz está passando. */
  isOpen: boolean;
}

export type OverlayPosition =
  | 'top-left'
  | 'top-center'
  | 'top-right'
  | 'bottom-left'
  | 'bottom-center'
  | 'bottom-right';

export interface OverlaySettings {
  volumeEnabled: boolean;
  volumePosition: OverlayPosition;
  microphoneEnabled: boolean;
  microphonePosition: OverlayPosition;
  /** Cor única da barra de volume; `null` usa a cor de cada canal. */
  volumeColor: string | null;
  microphoneColor: string;
  cueEnabled: boolean;
  cueVolume: number;
}

export interface Behavior {
  manageDefaultDevice: boolean;
  startWithWindows: boolean;
  fallbackVolumeLimit: number;
}

export interface MixerState {
  /** Desligado, cada canal tem um volume só; os da outra mixagem ficam guardados. */
  streamerMode: boolean;
  master: MixLevels;
  channels: Channel[];
  defaultChannel: string;
  /** Executável em minúsculas para o ID do canal. */
  routes: Record<string, string>;
  /** Nomes dados pelo usuário, com a mesma chave de `routes`. */
  applicationNames: Record<string, string>;
  /** Volume e mudo de cada programa, com a mesma chave; ausente é 100%. */
  applicationLevels: Record<string, Level>;
  /** Só os salvos pelo usuário; os prontos vêm de `getEqualizerPresets`. */
  equalizerPresets: EqualizerPreset[];
  /** Saídas em que o usuário disse se ouve por fone; nas outras, vale `AudioDevice.headphones`. */
  headphones: Record<string, boolean>;
  devices: Devices;
  microphone: MicrophoneProcessing;
  overlay: OverlaySettings;
  behavior: Behavior;
}

export interface AudioDevice {
  id: string;
  name: string;
  direction: 'output' | 'input';
  /** O Windows a informa como fone ou headset. */
  headphones: boolean;
  /** Canais do formato configurado no Windows; 0 se ele não informa. */
  channels: number;
}

export interface AudioApplication {
  executable: string;
  displayName: string;
  active: boolean;
}

export type StreamHealth = 'unassigned' | 'running' | 'failed';

export interface StreamStatus {
  role: DeviceRole;
  health: StreamHealth;
  detail: string | null;
}

/** Componente que o usuário instala à parte. */
export type OptionalFilter = 'missing' | 'installed' | 'failed';

export interface EngineStatus {
  streams: StreamStatus[];
  nvidiaFilter: OptionalFilter;
}

export type LevelPeak = Record<Mix, number>;

export interface Meters {
  master: LevelPeak;
  channels: Record<string, LevelPeak>;
  /** Pico de cada programa depois do volume dele e antes do canal. */
  applications: Record<string, number>;
}

export interface LevelFeedback {
  target: string;
  label: string;
  color: string;
  /** Vazio fora do modo streamer: há um nível só. */
  mixes: Mix[];
  volume: number;
  muted: boolean;
}

export type Command =
  | { type: 'setStreamerMode'; enabled: boolean }
  | { type: 'setVolume'; target: string; mix: MixSelection; volume: number }
  | { type: 'adjustVolume'; target: string; mix: MixSelection; delta: number }
  | { type: 'setMuted'; target: string; mix: MixSelection; muted: boolean }
  | { type: 'toggleMuted'; target: string; mix: MixSelection }
  | { type: 'addChannel'; name: string; color: string }
  | { type: 'updateChannel'; id: string; name?: string; color?: string }
  | { type: 'moveChannel'; id: string; index: number }
  | { type: 'removeChannel'; id: string }
  | { type: 'setDefaultChannel'; id: string }
  | { type: 'routeApplication'; executable: string; channel: string | null }
  | { type: 'setVolumeLocked'; target: string; mix: MixSelection; locked: boolean }
  | { type: 'renameApplication'; executable: string; name: string | null }
  | { type: 'setApplicationVolume'; executable: string; volume: number }
  | { type: 'adjustApplicationVolume'; executable: string; delta: number }
  | { type: 'setApplicationMuted'; executable: string; muted: boolean }
  | { type: 'toggleApplicationMuted'; executable: string }
  | { type: 'setEqualizerBands'; channel: string; bands: number[] }
  | { type: 'applyEqualizerPreset'; channel: string; preset: string }
  | { type: 'cycleEqualizerPreset'; channel: string; presets: string[] }
  | { type: 'saveEqualizerPreset'; channel: string; name: string }
  | { type: 'removeEqualizerPreset'; preset: string }
  | { type: 'setLeveling'; channel: string; strength: number }
  | { type: 'setSurround'; channel: string; enabled: boolean }
  | { type: 'setHeadphones'; device: string; enabled: boolean }
  | { type: 'setDevice'; role: DeviceRole; device: string | null }
  | { type: 'setMicrophoneProcessing'; settings: MicrophoneProcessing }
  | { type: 'setOverlay'; settings: OverlaySettings }
  | { type: 'setBehavior'; settings: Behavior };
