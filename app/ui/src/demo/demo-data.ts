import { BAND_FREQUENCIES, CALLS } from '../shared/contract';
import type {
  AudioApplication,
  AudioDevice,
  Channel,
  Devices,
  DeviceRole,
  EqualizerPreset,
  PresetGroup,
  MixLevels,
  MixerState,
} from '../shared/contract';

const COMMON_DEVICE = { headphones: false, channels: 2 };

const DEVICES: (Partial<AudioDevice> & Omit<AudioDevice, keyof typeof COMMON_DEVICE>)[] = [
  { id: 'speakers', name: 'Alto-falantes (Realtek Audio)', direction: 'output' },
  { id: 'headset', name: 'Headset (HyperX Cloud II)', direction: 'output', headphones: true },
  {
    id: 'cable-in',
    name: 'CABLE Input (VB-Audio Virtual Cable)',
    direction: 'output',
    channels: 8,
  },
  { id: 'cable-a-in', name: 'CABLE-A Input (VB-Audio Cable A)', direction: 'output' },
  { id: 'cable-b-in', name: 'CABLE-B Input (VB-Audio Cable B)', direction: 'output' },
  { id: 'usb-mic', name: 'Microfone (HyperX QuadCast)', direction: 'input' },
  { id: 'cable-out', name: 'CABLE Output (VB-Audio Virtual Cable)', direction: 'input' },
  { id: 'cable-a-out', name: 'CABLE-A Output (VB-Audio Cable A)', direction: 'input' },
  { id: 'cable-b-out', name: 'CABLE-B Output (VB-Audio Cable B)', direction: 'input' },
];

export const DEMO_DEVICES: AudioDevice[] = DEVICES.map((device) => ({
  ...COMMON_DEVICE,
  ...device,
}));

export const DEMO_APPLICATIONS: AudioApplication[] = [
  { executable: 'discord.exe', displayName: 'Discord', active: true },
  { executable: 'spotify.exe', displayName: 'Spotify', active: true },
  { executable: 'zen.exe', displayName: 'Zen Browser', active: false },
  { executable: 'pathofexile.exe', displayName: 'Path of Exile 2', active: true },
  { executable: 'steam.exe', displayName: 'Steam', active: false },
];

/** Entra na lista quando há uma entrada de chamadas escolhida. */
export const DEMO_CALLS: AudioApplication = {
  executable: CALLS,
  displayName: 'Chamadas',
  active: true,
};

/** Liga dez oitavas por retas, como `crates/core/src/equalizer.rs`. */
function fromOctaves(octaves: number[]): number[] {
  return BAND_FREQUENCIES.map((_, band) => {
    const place = Math.min(Math.max(band - 2, 0) / 3, octaves.length - 1);
    const from = octaves[Math.floor(place)] ?? 0;
    return from + ((octaves[Math.ceil(place)] ?? 0) - from) * (place % 1);
  });
}

const preset = (id: string, name: string, group: PresetGroup, octaves: number[]) => ({
  id,
  name,
  group,
  bands: fromOctaves(octaves),
});

/** Amostra dos ajustes de `crates/core/src/equalizer_presets.rs`. */
export const DEMO_PRESETS: EqualizerPreset[] = [
  preset('flat', 'Plano', 'general', [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
  preset('bass', 'Mais graves', 'general', [6, 5, 3, 1, 0, 0, 0, 0, 0, 0]),
  preset('night', 'Noturno', 'general', [-8, -6, -4, -1, 0, 1, 1, 0, -2, -3]),
  preset('footsteps', 'Passos', 'game', [-6, -5, -3, -1, 0, 1, 4, 5, 3, 0]),
  preset('immersive', 'Imersivo', 'game', [4, 4, 3, 0, -1, 0, 1, 2, 3, 3]),
  preset('rock', 'Rock', 'music', [4, 3, 1, -1, -1, 1, 2, 3, 3, 2]),
  preset('synthwave', 'Synthwave', 'music', [4, 5, 3, 0, -1, 0, 1, 2, 4, 4]),
  preset('hip-hop', 'Hip-hop e trap', 'music', [6, 5, 2, 0, -1, 0, 1, 1, 2, 3]),
  preset('movies', 'Filmes', 'video', [4, 4, 2, 0, 0, 1, 2, 2, 2, 2]),
  preset('series', 'Séries', 'video', [1, 1, 0, -1, 0, 2, 3, 2, 1, 1]),
  preset('podcast', 'Podcast', 'video', [-8, -3, 1, 1, 0, 1, 3, 2, 0, -2]),
  preset('clear-voice', 'Voz clara', 'voice', [-12, -8, -3, -2, 0, 1, 3, 4, 2, 0]),
];

/** Equalizador de um canal que ainda não foi mexido. */
export const flatEqualizer = () => ({ preset: 'flat', bands: [...DEMO_PRESETS[0]!.bands] });

const CONFIGURED_DEVICES: Devices = {
  sink: 'cable-in',
  monitor: 'headset',
  stream: 'cable-a-in',
  microphone: 'usb-mic',
  virtualMicrophone: 'cable-b-in',
  calls: null,
};

export const NO_DEVICES: Devices = {
  sink: null,
  monitor: null,
  stream: null,
  microphone: null,
  virtualMicrophone: null,
  calls: null,
};

export const DEVICE_ROLES = Object.keys(NO_DEVICES) as DeviceRole[];

export function levels(monitor: number, stream: number): MixLevels {
  return {
    monitor: { volume: monitor, muted: false, locked: false },
    stream: { volume: stream, muted: false, locked: false },
  };
}

export function createDemoState(): MixerState {
  const application = (id: string, name: string, color: string, mix: MixLevels): Channel => ({
    id,
    name,
    color,
    kind: 'application',
    levels: mix,
    equalizer: flatEqualizer(),
    leveling: 0,
    surround: false,
  });
  const media = levels(0.45, 0.4);
  media.stream.muted = true;
  const microphone = levels(1, 0.9);
  microphone.monitor.muted = true;

  return {
    streamerMode: true,
    master: levels(0.7, 1),
    channels: [
      application('game', 'Jogo', '#10b981', levels(0.8, 0.65)),
      application('chat', 'Chat', '#38bdf8', levels(0.7, 0.55)),
      application('media', 'Mídia', '#ec4899', media),
      application('aux', 'Auxiliar', '#8b5cf6', levels(0.6, 0.7)),
      {
        id: 'mic',
        name: 'Microfone',
        color: '#f59e0b',
        kind: 'microphone',
        levels: microphone,
        equalizer: flatEqualizer(),
        leveling: 0,
        surround: false,
      },
    ],
    defaultChannel: 'aux',
    routes: {
      'discord.exe': 'chat',
      'spotify.exe': 'media',
      'zen.exe': 'media',
      'pathofexile.exe': 'game',
    },
    applicationNames: {},
    applicationLevels: {},
    equalizerPresets: [],
    headphones: {},
    devices: { ...CONFIGURED_DEVICES },
    microphone: {
      noiseSuppression: true,
      suppressionModel: 'light',
      suppressionStrength: 1,
      gateEnabled: false,
      gateThresholdDb: -45,
    },
    overlay: {
      volumeEnabled: true,
      volumePosition: 'top-right',
      microphoneEnabled: true,
      microphonePosition: 'top-right',
      volumeColor: null,
      microphoneColor: '#e74856',
      cueEnabled: true,
      cueVolume: 0.6,
    },
    behavior: { manageDefaultDevice: false, startWithWindows: false, fallbackVolumeLimit: 0.4 },
  };
}
