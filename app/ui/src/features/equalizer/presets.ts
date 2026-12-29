import { createContext, useContext } from 'react';

import type { ChannelKind, EqualizerPreset, PresetGroup } from '../../shared/contract';

export const CUSTOM_LABEL = 'Personalizado';

export type PresetFilter = PresetGroup | 'all';

/** Na ordem em que aparecem. Os do usuário vêm antes: são os que ele procura mais. */
const GROUPS: readonly { value: PresetGroup; label: string }[] = [
  { value: 'custom', label: 'Salvos por você' },
  { value: 'general', label: 'Geral' },
  { value: 'game', label: 'Jogos' },
  { value: 'music', label: 'Música' },
  { value: 'video', label: 'Filmes e vídeos' },
  { value: 'voice', label: 'Microfone' },
];

export const PRESET_FILTERS: readonly { value: PresetFilter; label: string }[] = [
  { value: 'all', label: 'Todas' },
  ...GROUPS,
];

export interface PresetSection {
  group: PresetGroup;
  label: string;
  presets: EqualizerPreset[];
}

/** Os ajustes prontos seguidos dos salvos pelo usuário. */
export const EqualizerPresetsContext = createContext<EqualizerPreset[]>([]);

export function useEqualizerPresets(): EqualizerPreset[] {
  return useContext(EqualizerPresetsContext);
}

export function initialFilter(kind: ChannelKind): PresetFilter {
  return kind === 'microphone' ? 'voice' : 'all';
}

/** Uma seção por categoria, sem as vazias. */
export function presetSections(presets: EqualizerPreset[], filter: PresetFilter): PresetSection[] {
  return GROUPS.filter(({ value }) => filter === 'all' || filter === value)
    .map(({ value, label }) => ({
      group: value,
      label,
      presets: presets.filter(({ group }) => group === value),
    }))
    .filter((section) => section.presets.length > 0);
}
