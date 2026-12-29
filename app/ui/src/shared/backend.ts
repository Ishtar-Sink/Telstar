import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import type {
  AudioApplication,
  AudioDevice,
  Command,
  EngineStatus,
  EqualizerPreset,
  LevelFeedback,
  Meters,
  MicrophoneTestAction,
  MicrophoneTestStatus,
  MixerState,
} from './contract';

export type Unsubscribe = () => void;

/** Porta da interface para o mixer. As telas dependem dela, nunca do Tauri. */
export interface MixerBackend {
  getState(): Promise<MixerState>;
  getDevices(): Promise<AudioDevice[]>;
  getApplications(): Promise<AudioApplication[]>;
  /** Endereço da imagem, ou `null` quando o programa não tem ícone. */
  getApplicationIcon(executable: string): Promise<string | null>;
  getStatus(): Promise<EngineStatus>;
  getMeters(): Promise<Meters>;
  /** Os ajustes que vêm com o app. */
  getEqualizerPresets(): Promise<EqualizerPreset[]>;
  getMicrophoneTest(): Promise<MicrophoneTestStatus>;
  controlMicrophoneTest(action: MicrophoneTestAction): Promise<void>;
  execute(command: Command): Promise<MixerState>;
  hideVolumeOverlay(): Promise<void>;
  /** Ajusta a janela do painel à altura do conteúdo. */
  resizePanel(height: number): Promise<void>;
  hidePanel(): Promise<void>;
  /** Fecha o painel e abre a janela principal. */
  openMixer(): Promise<void>;
  onState(listener: (state: MixerState) => void): Promise<Unsubscribe>;
  onLevelFeedback(listener: (feedback: LevelFeedback) => void): Promise<Unsubscribe>;
}

export const tauriBackend: MixerBackend = {
  getState: () => invoke('get_state'),
  getDevices: () => invoke('get_devices'),
  getApplications: () => invoke('get_applications'),
  getApplicationIcon: async (executable) =>
    pngAddress(await invoke<ArrayBuffer>('get_application_icon', { executable })),
  getStatus: () => invoke('get_status'),
  getMeters: () => invoke('get_meters'),
  getEqualizerPresets: () => invoke('get_equalizer_presets'),
  getMicrophoneTest: () => invoke('get_microphone_test'),
  controlMicrophoneTest: (action) => invoke('control_microphone_test', { action }),
  execute: (command) => invoke('execute', { command }),
  hideVolumeOverlay: () => invoke('hide_volume_overlay'),
  resizePanel: (height) => invoke('resize_panel', { height }),
  hidePanel: () => invoke('hide_panel'),
  openMixer: () => invoke('open_mixer'),
  onState: (listener) => listen<MixerState>('mixer://state', (event) => listener(event.payload)),
  onLevelFeedback: (listener) =>
    listen<LevelFeedback>('mixer://level-feedback', (event) => listener(event.payload)),
};

function pngAddress(png: ArrayBuffer): string | null {
  if (png.byteLength === 0) return null;
  const bytes = Array.from(new Uint8Array(png), (byte) => String.fromCharCode(byte));
  return `data:image/png;base64,${btoa(bytes.join(''))}`;
}

/** Fora do Tauri, a interface roda sobre uma demonstração em memória. */
export async function resolveBackend(): Promise<MixerBackend> {
  if (isTauri()) return tauriBackend;
  const { createDemoBackend, readDemoScenario } = await import('../demo/demo-backend');
  return createDemoBackend({ scenario: readDemoScenario() });
}
