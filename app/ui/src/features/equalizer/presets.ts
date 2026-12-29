import { createContext, useContext } from 'react';

import type { EqualizerPreset, PresetGroup } from '../../shared/contract';

export const CUSTOM_LABEL = 'Personalizado';

const GROUPS: Record<PresetGroup, string> = {
  general: '',
  game: 'Jogo',
  music: 'Música',
  voice: 'Microfone',
  custom: 'Meu',
};

/** Os ajustes prontos seguidos dos salvos pelo usuário. */
export const EqualizerPresetsContext = createContext<EqualizerPreset[]>([]);

export function useEqualizerPresets(): EqualizerPreset[] {
  return useContext(EqualizerPresetsContext);
}

export function presetOption({ id, name, group }: EqualizerPreset) {
  const prefix = GROUPS[group];
  return { value: id, label: prefix ? `${prefix}: ${name}` : name };
}
