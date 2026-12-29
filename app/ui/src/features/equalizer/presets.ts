import { createContext, useContext } from 'react';

import type { ChannelKind, EqualizerPreset, PresetGroup } from '../../shared/contract';

export const CUSTOM_LABEL = 'Personalizado';

export type PresetFilter = PresetGroup | 'all';

/** Na ordem em que aparecem. */
export const PRESET_FILTERS: readonly { value: PresetFilter; label: string }[] = [
  { value: 'all', label: 'Todos' },
  { value: 'custom', label: 'Meus' },
  { value: 'general', label: 'Geral' },
  { value: 'game', label: 'Jogos' },
  { value: 'music', label: 'Música' },
  { value: 'video', label: 'Filmes e vídeos' },
  { value: 'voice', label: 'Microfone' },
];

export const GROUP_LABELS: Record<PresetGroup, string> = {
  custom: 'Meu',
  general: 'Geral',
  game: 'Jogo',
  music: 'Música',
  video: 'Vídeo',
  voice: 'Microfone',
};

/** Os ajustes prontos seguidos dos salvos pelo usuário. */
export const EqualizerPresetsContext = createContext<EqualizerPreset[]>([]);

export function useEqualizerPresets(): EqualizerPreset[] {
  return useContext(EqualizerPresetsContext);
}

export function initialFilter(kind: ChannelKind): PresetFilter {
  return kind === 'microphone' ? 'voice' : 'all';
}

/** Os do usuário vêm antes: são os que ele procura mais. */
export function filterPresets(presets: EqualizerPreset[], filter: PresetFilter): EqualizerPreset[] {
  if (filter !== 'all') return presets.filter(({ group }) => group === filter);
  const isOwn = ({ group }: EqualizerPreset) => group === 'custom';
  return [...presets.filter(isOwn), ...presets.filter((preset) => !isOwn(preset))];
}
