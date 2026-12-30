import {
  CALLS,
  FULL_LEVEL,
  MASTER,
  type Channel,
  type Command,
  type Equalizer,
  type Level,
  type Mix,
  type MixLevels,
  type MixSelection,
  type MixerState,
} from '../shared/contract';
import { availableMixes } from '../features/mixer/mixes';
import { clamp } from '../shared/format';
import { DEMO_PRESETS, flatEqualizer, levels } from './demo-data';

type CommandOf<T extends Command['type']> = Extract<Command, { type: T }>;

/** Imita as regras de `crates/core/src/command.rs` para a demonstração e os testes. */
export function applyCommand(state: MixerState, command: Command): MixerState {
  switch (command.type) {
    case 'setStreamerMode':
      return { ...state, streamerMode: command.enabled };
    case 'setVolume':
      return changeLevels(state, unlocked(state, command), (level) => ({
        ...level,
        volume: clamp(command.volume, 0, 1),
      }));
    case 'adjustVolume':
      return changeLevels(state, unlocked(state, command), (level) => ({
        ...level,
        volume: clamp(level.volume + command.delta, 0, 1),
      }));
    case 'setMuted':
      return changeLevels(state, command, (level) => ({ ...level, muted: command.muted }));
    case 'toggleMuted':
      return toggleMuted(state, command);
    case 'setVolumeLocked':
      return changeLevels(state, command, (level) => ({ ...level, locked: command.locked }));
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
    case 'renameApplication':
      return renameApplication(state, command);
    case 'setApplicationVolume':
      return changeApplication(state, command.executable, (level) => ({
        ...level,
        volume: clamp(command.volume, 0, 1),
      }));
    case 'adjustApplicationVolume':
      return changeApplication(state, command.executable, (level) => ({
        ...level,
        volume: clamp(level.volume + command.delta, 0, 1),
      }));
    case 'setApplicationMuted':
      return changeApplication(state, command.executable, (level) => ({
        ...level,
        muted: command.muted,
      }));
    case 'toggleApplicationMuted':
      return changeApplication(state, command.executable, (level) => ({
        ...level,
        muted: !level.muted,
      }));
    case 'setEqualizerBands':
      return setEqualizer(state, command.channel, { preset: null, bands: command.bands });
    case 'applyEqualizerPreset':
      return applyPreset(state, command.channel, command.preset);
    case 'cycleEqualizerPreset': {
      const current = findChannel(state, command.channel).equalizer.preset ?? '';
      const next = (command.presets.indexOf(current) + 1) % command.presets.length;
      return applyPreset(state, command.channel, command.presets[next] ?? '');
    }
    case 'saveEqualizerPreset':
      return savePreset(state, command);
    case 'removeEqualizerPreset':
      return removePreset(state, command.preset);
    case 'setLeveling':
      return updateById(state, command.channel, { leveling: clamp(command.strength, 0, 1) });
    case 'setSurround':
      requireApplicationChannel(state, command.channel);
      return updateById(state, command.channel, { surround: command.enabled });
    case 'setHeadphones':
      return {
        ...state,
        headphones: { ...state.headphones, [command.device]: command.enabled },
      };
    case 'setDevice':
      return setDevice(state, command);
    case 'setMicrophoneProcessing':
      return { ...state, microphone: command.settings };
    case 'setOverlay':
      return { ...state, overlay: command.settings };
    case 'setBehavior':
      return { ...state, behavior: command.settings };
  }
}

function changeApplication(
  state: MixerState,
  executable: string,
  change: (level: Level) => Level,
): MixerState {
  const key = executable.toLowerCase();
  const { [key]: current = FULL_LEVEL, ...others } = state.applicationLevels;
  const level = change(current);
  const isFull = level.volume === 1 && !level.muted;
  return { ...state, applicationLevels: isFull ? others : { ...others, [key]: level } };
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
  const mixes = selectMixes(state, target, mix);
  const changeMixes = (current: MixLevels): MixLevels => ({
    monitor: mixes.includes('monitor') ? change(current.monitor) : current.monitor,
    stream: mixes.includes('stream') ? change(current.stream) : current.stream,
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

/** Das mixagens pedidas, as que existem no modo atual. */
function selectMixes(state: MixerState, target: string, mix: MixSelection): Mix[] {
  const kind = target === MASTER ? 'application' : findChannel(state, target).kind;
  const mixes = availableMixes(state.streamerMode, kind).filter(
    (each) => mix === 'both' || mix === each,
  );
  if (mixes.length === 0) throw new Error('esta mixagem só existe no modo streamer');
  return mixes;
}

function toggleMuted(state: MixerState, { target, mix }: CommandOf<'toggleMuted'>): MixerState {
  const current = target === MASTER ? state.master : findChannel(state, target).levels;
  const muted = selectMixes(state, target, mix).some((each) => !current[each].muted);
  return changeLevels(state, { target, mix }, (level) => ({ ...level, muted }));
}

/** Das mixagens pedidas, as que podem mudar de volume. */
function unlocked(
  state: MixerState,
  { target, mix }: { target: string; mix: MixSelection },
): { target: string; mix: MixSelection } {
  const channel = target === MASTER ? null : findChannel(state, target);
  const levels = channel?.levels ?? state.master;
  const free = selectMixes(state, target, mix).filter((each) => !levels[each].locked);
  if (free.length === 0) throw new Error(`o volume de ${channel?.name ?? 'Geral'} está bloqueado`);
  return { target, mix: free.length === 2 ? 'both' : free[0]! };
}

function updateById(state: MixerState, id: string, change: Partial<Channel>): MixerState {
  findChannel(state, id);
  return {
    ...state,
    channels: state.channels.map((channel) =>
      channel.id === id ? { ...channel, ...change } : channel,
    ),
  };
}

function renameApplication(
  state: MixerState,
  { executable, name }: CommandOf<'renameApplication'>,
): MixerState {
  const { [executable.toLowerCase()]: _, ...applicationNames } = state.applicationNames;
  if (name !== null) applicationNames[executable.toLowerCase()] = requireName(name);
  return { ...state, applicationNames };
}

function setEqualizer(state: MixerState, id: string, equalizer: Equalizer): MixerState {
  return updateById(state, id, { equalizer });
}

function applyPreset(state: MixerState, channel: string, id: string): MixerState {
  const preset = [...DEMO_PRESETS, ...state.equalizerPresets].find((it) => it.id === id);
  if (!preset) throw new Error(`ajuste de equalizador desconhecido: ${id}`);
  return setEqualizer(state, channel, { preset: id, bands: preset.bands });
}

function savePreset(
  state: MixerState,
  { channel, name }: CommandOf<'saveEqualizerPreset'>,
): MixerState {
  const { bands } = findChannel(state, channel).equalizer;
  const saved = requireName(name);
  const own = state.equalizerPresets;
  let number = 1;
  while (own.some((preset) => preset.id === `preset-${number}`)) number += 1;
  const id = own.find((preset) => preset.name === saved)?.id ?? `preset-${number}`;
  const others = own.filter((preset) => preset.id !== id);
  const equalizerPresets = [...others, { id, name: saved, group: 'custom' as const, bands }];
  return applyPreset({ ...state, equalizerPresets }, channel, id);
}

function removePreset(state: MixerState, id: string): MixerState {
  return {
    ...state,
    equalizerPresets: state.equalizerPresets.filter((preset) => preset.id !== id),
    channels: state.channels.map((channel) =>
      channel.equalizer.preset === id
        ? { ...channel, equalizer: { ...channel.equalizer, preset: null } }
        : channel,
    ),
  };
}

function requireName(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) throw new Error('nome vazio');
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
    equalizer: flatEqualizer(),
    leveling: 0,
    surround: false,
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

/** As chamadas nascem no canal de conversa; a rota que o usuário escolher depois fica. */
function setDevice(state: MixerState, { role, device }: CommandOf<'setDevice'>): MixerState {
  const next = { ...state, devices: { ...state.devices, [role]: device } };
  const hasChat = state.channels.some((channel) => channel.id === 'chat');
  if (role !== 'calls' || !device || !hasChat || state.routes[CALLS]) return next;
  return { ...next, routes: { ...state.routes, [CALLS]: 'chat' } };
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
