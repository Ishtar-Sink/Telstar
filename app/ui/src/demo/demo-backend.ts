import type { MixerBackend } from '../shared/backend';
import {
  MIXES,
  type AudioDevice,
  type EngineStatus,
  type LevelFeedback,
  type LevelPeak,
  type Meters,
  type MixLevels,
  type MixerState,
} from '../shared/contract';
import { applyCommand } from './apply-command';
import {
  createDemoState,
  DEMO_APPLICATIONS,
  DEMO_DEVICES,
  DEMO_PRESETS,
  DEVICE_ROLES,
  NO_DEVICES,
} from './demo-data';
import { createDemoMicrophoneTest } from './demo-microphone-test';

const SCENARIOS = ['ready', 'first-run', 'unconfigured', 'failure', 'muted', 'many'] as const;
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
    getApplications: async () => DEMO_APPLICATIONS,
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
    case 'muted':
      return applyCommand(state, { type: 'setMuted', target: 'chat', mix: 'both', muted: true });
    case 'many':
      return [
        { name: 'Alertas', color: '#ef4444' },
        { name: 'Navegador de músicas', color: '#eab308' },
        { name: 'Sistema', color: '#64748b' },
      ].reduce((current, channel) => applyCommand(current, { type: 'addChannel', ...channel }), state);
    default:
      return state;
  }
}

function scenarioDevices(scenario: DemoScenario): AudioDevice[] {
  if (scenario !== 'first-run') return DEMO_DEVICES;
  return DEMO_DEVICES.filter((device) => !device.name.startsWith('CABLE'));
}

function demoStatus(state: MixerState, scenario: DemoScenario): EngineStatus {
  return {
    streams: DEVICE_ROLES.map((role) => {
      if (!state.devices[role]) return { role, health: 'unassigned', detail: null };
      if (scenario === 'failure' && role === 'monitor') {
        return { role, health: 'failed', detail: 'O dispositivo foi desconectado.' };
      }
      return { role, health: 'running', detail: null };
    }),
  };
}

const RHYTHMS: Record<string, number> = { game: 1.3, chat: 2.1, media: 3.4, mic: 1.7 };

function demoMeters(state: MixerState, seconds: number): Meters {
  const gain = (levels: MixLevels, mix: 'monitor' | 'stream') =>
    levels[mix].muted ? 0 : levels[mix].volume ** 3;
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
  return { master, channels };
}

function demoFeedback(state: MixerState, step: number): LevelFeedback {
  const channel = state.channels[step % state.channels.length]!;
  const mixes: LevelFeedback['mixes'] = step % 3 === 2 ? ['monitor', 'stream'] : [MIXES[step % 2]!];
  const level = channel.levels[mixes[0]!];
  const color = state.overlay.volumeColor ?? channel.color;
  return { target: channel.id, label: channel.name, color, mixes, ...level };
}
