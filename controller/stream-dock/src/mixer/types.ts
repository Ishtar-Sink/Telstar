/** Espelho das partes usadas do JSON de `crates/core`. */
export const MASTER_TARGET = "master";
export const MASTER_LABEL = "Geral";

/** Chave dos sons do próprio Windows, que não vêm de um executável. */
export const SYSTEM_SOUNDS = "system-sounds";
/** Chave do som que chega pela entrada de chamadas. */
export const CALLS = "calls";

export type MixSelection = "monitor" | "stream" | "both";

export interface Level {
  volume: number;
  muted: boolean;
  /** Volume bloqueado; o mudo continua livre. Ausente num app anterior à 0.8.0. */
  locked?: boolean;
}

export interface MixLevels {
  monitor: Level;
  stream: Level;
}

export interface Channel {
  id: string;
  name: string;
  color: string;
  kind: "application" | "microphone";
  levels: MixLevels;
  /** Ausente num app anterior à 0.2.0. `preset` é `null` num ajuste feito à mão. */
  equalizer?: { preset: string | null };
  /** Força do nivelador, de 0 a 1. Ausente num app anterior à 0.5.0. */
  leveling?: number;
  /** Ausente num app anterior à 0.10.0. */
  surround?: boolean;
}

export interface EqualizerPreset {
  id: string;
  name: string;
}

/** O comando leva as configurações inteiras; as que o plugin não usa passam intactas. */
export interface MicrophoneProcessing {
  noiseSuppression: boolean;
  suppressionModel?: "light" | "advanced" | "nvidia";
  gateEnabled: boolean;
}

export interface MixerState {
  /** Ausente num app anterior à 0.9.0, que sempre tem as duas mixagens. */
  streamerMode?: boolean;
  master: MixLevels;
  channels: Channel[];
  /** Os ajustes salvos pelo usuário. */
  equalizerPresets?: EqualizerPreset[];
  /** Nomes dados pelo usuário aos programas, por executável. */
  applicationNames?: Record<string, string>;
  /** Só os programas fora de 100%. Ausente num app anterior à 0.6.0. */
  applicationLevels?: Record<string, Level>;
  /** Canal escolhido para cada programa. */
  routes?: Record<string, string>;
  microphone: MicrophoneProcessing;
  devices: {
    sink: string | null;
    monitor: string | null;
    stream: string | null;
    microphone: string | null;
    virtualMicrophone: string | null;
    /** Ausente num app anterior à 0.7.0. */
    calls?: string | null;
  };
}

export interface AudioDevice {
  id: string;
  name: string;
  direction: "output" | "input";
}

/** Programa aberto que usa o som. */
export interface AudioApplication {
  executable: string;
  displayName: string;
}

/** Papéis que o controlador pode trocar; os cabos são assunto do app. */
export type SwitchableRole = "monitor" | "microphone";

export type LevelCommand =
  | { type: "setVolume"; target: string; mix: MixSelection; volume: number }
  | { type: "adjustVolume"; target: string; mix: MixSelection; delta: number }
  | { type: "setMuted"; target: string; mix: MixSelection; muted: boolean }
  | { type: "toggleMuted"; target: string; mix: MixSelection }
  | { type: "setVolumeLocked"; target: string; mix: MixSelection; locked: boolean };

/** O volume de um programa é um só, igual nas duas mixagens. */
export type ApplicationCommand =
  | { type: "setApplicationVolume"; executable: string; volume: number }
  | { type: "adjustApplicationVolume"; executable: string; delta: number }
  | { type: "toggleApplicationMuted"; executable: string };

export type EqualizerCommand =
  | { type: "applyEqualizerPreset"; channel: string; preset: string }
  | { type: "cycleEqualizerPreset"; channel: string; presets: string[] };

export type Command =
  | LevelCommand
  | ApplicationCommand
  | EqualizerCommand
  | { type: "setStreamerMode"; enabled: boolean }
  | { type: "setLeveling"; channel: string; strength: number }
  | { type: "setSurround"; channel: string; enabled: boolean }
  | { type: "setMicrophoneProcessing"; settings: MicrophoneProcessing }
  | { type: "setDevice"; role: SwitchableRole; device: string };
