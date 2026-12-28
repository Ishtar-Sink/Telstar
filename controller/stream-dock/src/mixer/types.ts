/** Espelho das partes usadas do JSON de `crates/core`. */
export const MASTER_TARGET = "master";
export const MASTER_LABEL = "Geral";

export type MixSelection = "monitor" | "stream" | "both";

export interface Level {
  volume: number;
  muted: boolean;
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
}

export interface MixerState {
  master: MixLevels;
  channels: Channel[];
  devices: {
    sink: string | null;
    monitor: string | null;
    stream: string | null;
    microphone: string | null;
    virtualMicrophone: string | null;
  };
}

export interface AudioDevice {
  id: string;
  name: string;
  direction: "output" | "input";
}

/** Papéis que o controlador pode trocar; os cabos são assunto do app. */
export type SwitchableRole = "monitor" | "microphone";

export type LevelCommand =
  | { type: "setVolume"; target: string; mix: MixSelection; volume: number }
  | { type: "adjustVolume"; target: string; mix: MixSelection; delta: number }
  | { type: "setMuted"; target: string; mix: MixSelection; muted: boolean }
  | { type: "toggleMuted"; target: string; mix: MixSelection };

export type Command = LevelCommand | { type: "setDevice"; role: SwitchableRole; device: string };
