import type {
  AudioApplication,
  AudioDevice,
  Channel,
  Devices,
  DeviceRole,
  MixLevels,
  MixerState,
} from '../shared/contract';

export const DEMO_DEVICES: AudioDevice[] = [
  { id: 'speakers', name: 'Alto-falantes (Realtek Audio)', direction: 'output' },
  { id: 'headset', name: 'Headset (HyperX Cloud II)', direction: 'output' },
  { id: 'cable-in', name: 'CABLE Input (VB-Audio Virtual Cable)', direction: 'output' },
  { id: 'cable-a-in', name: 'CABLE-A Input (VB-Audio Cable A)', direction: 'output' },
  { id: 'cable-b-in', name: 'CABLE-B Input (VB-Audio Cable B)', direction: 'output' },
  { id: 'usb-mic', name: 'Microfone (HyperX QuadCast)', direction: 'input' },
  { id: 'cable-out', name: 'CABLE Output (VB-Audio Virtual Cable)', direction: 'input' },
  { id: 'cable-a-out', name: 'CABLE-A Output (VB-Audio Cable A)', direction: 'input' },
  { id: 'cable-b-out', name: 'CABLE-B Output (VB-Audio Cable B)', direction: 'input' },
];

export const DEMO_APPLICATIONS: AudioApplication[] = [
  { executable: 'discord.exe', displayName: 'Discord', active: true },
  { executable: 'spotify.exe', displayName: 'Spotify', active: true },
  { executable: 'zen.exe', displayName: 'Zen Browser', active: false },
  { executable: 'pathofexile.exe', displayName: 'Path of Exile 2', active: true },
  { executable: 'steam.exe', displayName: 'Steam', active: false },
];

const CONFIGURED_DEVICES: Devices = {
  sink: 'cable-in',
  monitor: 'headset',
  stream: 'cable-a-in',
  microphone: 'usb-mic',
  virtualMicrophone: 'cable-b-in',
};

export const NO_DEVICES: Devices = {
  sink: null,
  monitor: null,
  stream: null,
  microphone: null,
  virtualMicrophone: null,
};

export const DEVICE_ROLES = Object.keys(NO_DEVICES) as DeviceRole[];

export function levels(monitor: number, stream: number): MixLevels {
  return {
    monitor: { volume: monitor, muted: false },
    stream: { volume: stream, muted: false },
  };
}

export function createDemoState(): MixerState {
  const application = (id: string, name: string, color: string, mix: MixLevels): Channel => ({
    id,
    name,
    color,
    kind: 'application',
    levels: mix,
  });
  const media = levels(0.45, 0.4);
  media.stream.muted = true;
  const microphone = levels(1, 0.9);
  microphone.monitor.muted = true;

  return {
    master: levels(0.7, 1),
    channels: [
      application('game', 'Jogo', '#10b981', levels(0.8, 0.65)),
      application('chat', 'Chat', '#38bdf8', levels(0.7, 0.55)),
      application('media', 'Mídia', '#ec4899', media),
      application('aux', 'Auxiliar', '#8b5cf6', levels(0.6, 0.7)),
      { id: 'mic', name: 'Microfone', color: '#f59e0b', kind: 'microphone', levels: microphone },
    ],
    defaultChannel: 'aux',
    routes: {
      'discord.exe': 'chat',
      'spotify.exe': 'media',
      'zen.exe': 'media',
      'pathofexile.exe': 'game',
    },
    devices: { ...CONFIGURED_DEVICES },
    microphone: { noiseSuppression: true, gateEnabled: false, gateThresholdDb: -45 },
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
