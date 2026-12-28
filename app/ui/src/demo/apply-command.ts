import {
  MASTER,
  type Channel,
  type Command,
  type Level,
  type MixLevels,
  type MixSelection,
  type MixerState,
} from '../shared/contract';
import { clamp } from '../shared/format';
import { levels } from './demo-data';

type CommandOf<T extends Command['type']> = Extract<Command, { type: T }>;

/** Imita as regras de `crates/core/src/command.rs` para a demonstração e os testes. */
export function applyCommand(state: MixerState, command: Command): MixerState {
  switch (command.type) {
    case 'setVolume':
      return changeLevels(state, command, (level) => ({
        ...level,
        volume: clamp(command.volume, 0, 1),
      }));
    case 'adjustVolume':
      return changeLevels(state, command, (level) => ({
        ...level,
        volume: clamp(level.volume + command.delta, 0, 1),
      }));
    case 'setMuted':
      return changeLevels(state, command, (level) => ({ ...level, muted: command.muted }));
    case 'toggleMuted':
      return toggleMuted(state, command);
    case 'addChannel':
      return addChannel(state, command);
    case 'updateChannel':
      return updateChannel(state, command);
    case 'moveChannel':
      return moveChannel(state, command);
    case 'removeChannel':
      return removeChannel(state, command.id);
    case 'setDefaultChannel':
      requireApplicationChannel(state, command.id);
      return { ...state, defaultChannel: command.id };
    case 'routeApplication':
      return routeApplication(state, command);
    case 'setDevice':
      return { ...state, devices: { ...state.devices, [command.role]: command.device } };
    case 'setMicrophoneProcessing':
      return { ...state, microphone: command.settings };
    case 'setOverlay':
      return { ...state, overlay: command.settings };
    case 'setBehavior':
      return { ...state, behavior: command.settings };
  }
}

function findChannel(state: MixerState, id: string): Channel {
  const channel = state.channels.find((candidate) => candidate.id === id);
  if (!channel) throw new Error(`canal desconhecido: ${id}`);
  return channel;
}

function requireApplicationChannel(state: MixerState, id: string): void {
  if (findChannel(state, id).kind !== 'application') {
    throw new Error(`o canal ${id} não recebe programas`);
  }
}

function changeLevels(
  state: MixerState,
  { target, mix }: { target: string; mix: MixSelection },
  change: (level: Level) => Level,
): MixerState {
  const changeMixes = (current: MixLevels): MixLevels => ({
    monitor: mix === 'stream' ? current.monitor : change(current.monitor),
    stream: mix === 'monitor' ? current.stream : change(current.stream),
  });
  if (target === MASTER) return { ...state, master: changeMixes(state.master) };
  findChannel(state, target);
  return {
    ...state,
    channels: state.channels.map((channel) =>
      channel.id === target ? { ...channel, levels: changeMixes(channel.levels) } : channel,
    ),
  };
}

function toggleMuted(state: MixerState, { target, mix }: CommandOf<'toggleMuted'>): MixerState {
  const current = target === MASTER ? state.master : findChannel(state, target).levels;
  const selected = mix === 'both' ? [current.monitor, current.stream] : [current[mix]];
  const muted = selected.some((level) => !level.muted);
  return changeLevels(state, { target, mix }, (level) => ({ ...level, muted }));
}

function requireName(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) throw new Error('nome de canal vazio');
  return trimmed;
}

function addChannel(state: MixerState, { name, color }: CommandOf<'addChannel'>): MixerState {
  let number = 1;
  while (state.channels.some((channel) => channel.id === `channel-${number}`)) number += 1;
  const channel: Channel = {
    id: `channel-${number}`,
    name: requireName(name),
    color,
    kind: 'application',
    levels: levels(0.7, 0.7),
  };
  return { ...state, channels: [...state.channels, channel] };
}

function updateChannel(
  state: MixerState,
  { id, name, color }: CommandOf<'updateChannel'>,
): MixerState {
  const current = findChannel(state, id);
  const updated = {
    ...current,
    name: name === undefined ? current.name : requireName(name),
    color: color ?? current.color,
  };
  return {
    ...state,
    channels: state.channels.map((channel) => (channel.id === id ? updated : channel)),
  };
}

function moveChannel(state: MixerState, { id, index }: CommandOf<'moveChannel'>): MixerState {
  const channel = findChannel(state, id);
  const channels = state.channels.filter((candidate) => candidate.id !== id);
  channels.splice(index, 0, channel);
  return { ...state, channels };
}

function removeChannel(state: MixerState, id: string): MixerState {
  if (findChannel(state, id).kind === 'microphone' || id === state.defaultChannel) {
    throw new Error(`o canal ${id} não pode ser removido`);
  }
  return {
    ...state,
    channels: state.channels.filter((channel) => channel.id !== id),
    routes: Object.fromEntries(Object.entries(state.routes).filter(([, target]) => target !== id)),
  };
}

function routeApplication(
  state: MixerState,
  { executable, channel }: CommandOf<'routeApplication'>,
): MixerState {
  const key = executable.toLowerCase();
  const routes = { ...state.routes };
  if (channel === null) {
    delete routes[key];
  } else {
    requireApplicationChannel(state, channel);
    routes[key] = channel;
  }
  return { ...state, routes };
}
