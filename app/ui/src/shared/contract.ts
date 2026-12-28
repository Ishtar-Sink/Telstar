// Espelho dos tipos de `crates/core`. Uma mudança lá precisa chegar aqui.

/** Chave dos sons do próprio Windows em `routes`: eles não vêm de um executável. */
export const SYSTEM_SOUNDS = 'system-sounds';

export const MASTER = 'master';

export type Mix = 'monitor' | 'stream';
export type MixSelection = Mix | 'both';
export const MIXES: readonly Mix[] = ['monitor', 'stream'];

export interface Level {
  /** Posição do controle, de 0 a 1; não é ganho. */
  volume: number;
  muted: boolean;
}

export type MixLevels = Record<Mix, Level>;

export type ChannelKind = 'application' | 'microphone';

export interface Channel {
  id: string;
  name: string;
  /** Cor em `#rrggbb`. */
  color: string;
  kind: ChannelKind;
  levels: MixLevels;
}

export type DeviceRole = 'sink' | 'monitor' | 'stream' | 'microphone' | 'virtualMicrophone';
export type Devices = Record<DeviceRole, string | null>;

export interface MicrophoneProcessing {
  noiseSuppression: boolean;
  gateEnabled: boolean;
  gateThresholdDb: number;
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
  master: MixLevels;
  channels: Channel[];
  defaultChannel: string;
  /** Executável em minúsculas para o ID do canal. */
  routes: Record<string, string>;
  devices: Devices;
  microphone: MicrophoneProcessing;
  overlay: OverlaySettings;
  behavior: Behavior;
}

export interface AudioDevice {
  id: string;
  name: string;
  direction: 'output' | 'input';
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

export interface EngineStatus {
  streams: StreamStatus[];
}

export type LevelPeak = Record<Mix, number>;

export interface Meters {
  master: LevelPeak;
  channels: Record<string, LevelPeak>;
}

export interface LevelFeedback {
  target: string;
  label: string;
  color: string;
  mixes: Mix[];
  volume: number;
  muted: boolean;
}

export type Command =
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
  | { type: 'setDevice'; role: DeviceRole; device: string | null }
  | { type: 'setMicrophoneProcessing'; settings: MicrophoneProcessing }
  | { type: 'setOverlay'; settings: OverlaySettings }
  | { type: 'setBehavior'; settings: Behavior };
