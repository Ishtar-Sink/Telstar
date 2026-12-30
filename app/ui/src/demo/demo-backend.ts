import type { MixerBackend } from '../shared/backend';
import {
  FULL_LEVEL,
  MIXES,
  type AudioDevice,
  type EngineStatus,
  type Level,
  type LevelFeedback,
  type LevelPeak,
  type Meters,
  type MixLevels,
  type MixerState,
} from '../shared/contract';
import { availableMixes } from '../features/mixer/mixes';
import { readDeviceRoles } from '../features/settings/device-roles';
import { applyCommand } from './apply-command';
import {
  createDemoState,
  DEMO_APPLICATIONS,
  DEMO_CALLS,
  DEMO_DEVICES,
  DEMO_PRESETS,
  DEVICE_ROLES,
  NO_DEVICES,
} from './demo-data';
import { createDemoMicrophoneTest } from './demo-microphone-test';

const SCENARIOS = [
  'ready',
  'first-run',
  'unconfigured',
  'failure',
  'muted',
  'many',
  'simple',
  'stereo-cable',
] as const;
export type DemoScenario = (typeof SCENARIOS)[number];

const LATENCY_MS = 30;
const FEEDBACK_EVERY_MS = 3000;

/** `?demo=first-run`, por exemplo, abre a demonstração sem os cabos instalados. */
export function readDemoScenario(): DemoScenario {
  const requested = new URLSearchParams(window.location.search).get('demo');
  return SCENARIOS.find((scenario) => scenario === requested) ?? 'ready';
}

export interface DemoOptions {
  scenario?: DemoScenario;
  latencyMs?: number;
}

export function createDemoBackend({
  scenario = 'ready',
  latencyMs = LATENCY_MS,
}: DemoOptions = {}): MixerBackend {
  let state = scenarioState(scenario);
  const devices = scenarioDevices(scenario);
  const microphoneTest = createDemoMicrophoneTest();
  const stateListeners = new Set<(state: MixerState) => void>();
  const latency = () => new Promise((resolve) => setTimeout(resolve, latencyMs));

  return {
    getState: async () => state,
    getDevices: async () => devices,
    getApplications: async () =>
      state.devices.calls ? [...DEMO_APPLICATIONS, DEMO_CALLS] : DEMO_APPLICATIONS,
    getApplicationIcon: async (executable) => demoIcon(executable),
    getStatus: async () => demoStatus(state, scenario),
    getMeters: async () => demoMeters(state, performance.now() / 1000),
    getEqualizerPresets: async () => DEMO_PRESETS,
    getMicrophoneTest: async () => microphoneTest.status(),
    controlMicrophoneTest: async (action) => microphoneTest.control(action),
    async execute(command) {
      await latency();
      state = applyCommand(state, command);
      stateListeners.forEach((listener) => listener(state));
      return state;
    },
    hideVolumeOverlay: async () => {},
    resizePanel: async () => {},
    hidePanel: async () => {},
    openMixer: async () => {},
    async onState(listener) {
      stateListeners.add(listener);
      return () => stateListeners.delete(listener);
    },
    async onLevelFeedback(listener) {
      let step = 0;
      const emit = () => listener(demoFeedback(state, step++));
      const first = setTimeout(emit, 100);
      const timer = setInterval(emit, FEEDBACK_EVERY_MS);
      return () => {
        clearTimeout(first);
        clearInterval(timer);
      };
    },
  };
}

function scenarioState(scenario: DemoScenario): MixerState {
  const state = createDemoState();
  switch (scenario) {
    case 'first-run':
    case 'unconfigured':
      return { ...state, devices: { ...NO_DEVICES } };
    case 'simple':
      return applyCommand(state, { type: 'setStreamerMode', enabled: false });
    case 'muted':
      return applyCommand(state, { type: 'setMuted', target: 'chat', mix: 'both', muted: true });
    case 'many':
      return [
        { name: 'Alertas', color: '#ef4444' },
        { name: 'Navegador de músicas', color: '#eab308' },
        { name: 'Sistema', color: '#64748b' },
      ].reduce(
        (current, channel) => applyCommand(current, { type: 'addChannel', ...channel }),
        applyCommand(
          applyCommand(state, {
            type: 'setApplicationVolume',
            executable: 'spotify.exe',
            volume: 0.5,
          }),
          { type: 'setApplicationMuted', executable: 'discord.exe', muted: true },
        ),
      );
    default:
      return state;
  }
}

function scenarioDevices(scenario: DemoScenario): AudioDevice[] {
  switch (scenario) {
    case 'first-run':
      return DEMO_DEVICES.filter((device) => !device.name.startsWith('CABLE'));
    case 'stereo-cable':
      return DEMO_DEVICES.map((device) => ({ ...device, channels: 2 }));
    default:
      return DEMO_DEVICES;
  }
}

function demoStatus(state: MixerState, scenario: DemoScenario): EngineStatus {
  const { chosen } = readDeviceRoles(state);
  return {
    streams: DEVICE_ROLES.map((role) => {
      if (!chosen[role]) return { role, health: 'unassigned', detail: null };
      if (scenario === 'failure' && role === 'monitor') {
        return { role, health: 'failed', detail: 'O dispositivo foi desconectado.' };
      }
      return { role, health: 'running', detail: null };
    }),
    nvidiaFilter: 'missing',
  };
}

const RHYTHMS: Record<string, number> = { game: 1.3, chat: 2.1, media: 3.4, mic: 1.7 };

function demoMeters(state: MixerState, seconds: number): Meters {
  const levelGain = ({ muted, volume }: Level) => (muted ? 0 : volume ** 3);
  const gain = (levels: MixLevels, mix: 'monitor' | 'stream') => levelGain(levels[mix]);
  const channels: Record<string, LevelPeak> = {};
  const master: LevelPeak = { monitor: 0, stream: 0 };

  for (const channel of state.channels) {
    const rhythm = RHYTHMS[channel.id];
    const source = rhythm
      ? 0.35 + 0.35 * Math.abs(Math.sin(seconds * rhythm)) + 0.25 * Math.random()
      : 0;
    const peak: LevelPeak = { monitor: 0, stream: 0 };
    for (const mix of MIXES) {
      peak[mix] = source * gain(channel.levels, mix);
      master[mix] = Math.min(1, master[mix] + peak[mix] * gain(state.master, mix));
    }
    channels[channel.id] = peak;
  }
  const applications = DEMO_APPLICATIONS.filter(({ active }) => active).map(({ executable }) => {
    const level = state.applicationLevels[executable] ?? FULL_LEVEL;
    const rhythm = RHYTHMS[state.routes[executable] ?? state.defaultChannel] ?? 1;
    const source = 0.35 + 0.35 * Math.abs(Math.sin(seconds * rhythm)) + 0.25 * Math.random();
    return [executable, source * levelGain(level)];
  });
  return { master, channels, applications: Object.fromEntries(applications) };
}

const ICON_COLORS: Record<string, string> = {
  'discord.exe': '#5865f2',
  'spotify.exe': '#1db954',
  'zen.exe': '#d97757',
  'pathofexile.exe': '#7c2d12',
};

/** Um quadrado com a inicial; o Steam fica sem ícone para mostrar o substituto. */
function demoIcon(executable: string): string | null {
  const color = ICON_COLORS[executable];
  if (!color) return null;
  const image = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32"
    height="32" rx="7" fill="${color}"/><text x="16" y="23" text-anchor="middle" fill="#fff"
    font-family="sans-serif" font-size="19" font-weight="700">${executable[0]!.toUpperCase()}</text></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(image)}`;
}

function demoFeedback(state: MixerState, step: number): LevelFeedback {
  const channel = state.channels[step % state.channels.length]!;
  const available = availableMixes(state.streamerMode, channel.kind);
  const changed = step % 3 === 2 ? available : [available[step % available.length]!];
  const level = channel.levels[changed[0]!];
  const mixes = state.streamerMode ? [...changed] : [];
  const color = state.overlay.volumeColor ?? channel.color;
  return { target: channel.id, label: channel.name, color, mixes, ...level };
}
