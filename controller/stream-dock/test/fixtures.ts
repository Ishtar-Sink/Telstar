import type { Logger } from "../src/logger";
import type { MixerSnapshot } from "../src/mixer/mixer-client";
import type { AudioApplication, AudioDevice, EqualizerPreset, MixerState } from "../src/mixer/types";

export const silentLogger: Logger = { info: () => {}, error: () => {} };

const level = (volume: number, muted = false) => ({ volume, muted, locked: false });

export function createState(): MixerState {
  return {
    streamerMode: true,
    master: { monitor: level(0.7), stream: level(1) },
    channels: [
      {
        id: "game",
        name: "Jogo",
        color: "#10b981",
        kind: "application",
        levels: { monitor: level(0.7), stream: level(0.4) },
        equalizer: { preset: "flat" },
        leveling: 0,
        surround: false,
      },
      {
        id: "mic",
        name: "Microfone",
        color: "#f59e0b",
        kind: "microphone",
        levels: { monitor: level(1, true), stream: level(1) },
        equalizer: { preset: null },
      },
    ],
    equalizerPresets: [{ id: "preset-1", name: "Meu som" }],
    applicationNames: { "game.exe": "Meu jogo" },
    applicationLevels: { "spotify.exe": level(0.5) },
    routes: { "system-sounds": "game" },
    microphone: { noiseSuppression: true, suppressionModel: "light", gateEnabled: false },
    devices: {
      sink: "cable-in",
      monitor: "phones",
      stream: "cable-obs",
      microphone: "usb-mic",
      virtualMicrophone: "cable-b-in",
    },
  };
}

export const DEVICES: AudioDevice[] = [
  { id: "cable-in", name: "CABLE Input (VB-Audio Virtual Cable)", direction: "output" },
  { id: "cable-obs", name: "CABLE-A Input (VB-Audio Cable A)", direction: "output" },
  { id: "cable-b-in", name: "Alto-falantes (Cabo Genérico)", direction: "output" },
  { id: "phones", name: "Fone de ouvido (Arctis Nova)", direction: "output" },
  { id: "speakers", name: "Caixas", direction: "output" },
  { id: "cable-out", name: "CABLE Output (VB-Audio Virtual Cable)", direction: "input" },
  { id: "cable-b-out", name: "Microfone (Cabo Genérico)", direction: "input" },
  { id: "usb-mic", name: "Microfone (fifine Microphone)", direction: "input" },
  { id: "headset-mic", name: "Microfone do Headset (CORSAIR VIRTUOSO)", direction: "input" },
];

export const APPLICATIONS: AudioApplication[] = [
  { executable: "discord.exe", displayName: "Discord" },
  { executable: "spotify.exe", displayName: "Spotify" },
];

export const PRESETS: EqualizerPreset[] = [
  { id: "flat", name: "Plano" },
  { id: "footsteps", name: "Passos" },
  { id: "warm-voice", name: "Voz encorpada" },
];

export function createSnapshot(change: (state: MixerState) => void = () => {}): MixerSnapshot {
  const state = createState();
  change(state);
  const presets = [...PRESETS, ...(state.equalizerPresets ?? [])];
  return { state, devices: DEVICES, applications: APPLICATIONS, presets };
}

export async function waitUntil(condition: () => boolean, timeoutMs = 5000): Promise<void> {
  const deadline = performance.now() + timeoutMs;
  while (!condition()) {
    if (performance.now() > deadline) throw new Error(`Tempo esgotado: ${condition}`);
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
}
