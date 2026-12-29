import { SlidersVertical } from 'lucide-react';

import type { Channel } from '../../shared/contract';
import styles from './equalizer-button.module.css';
import { CUSTOM_LABEL, useEqualizerPresets } from './presets';

interface EqualizerButtonProps {
  channel: Channel;
  onOpen: () => void;
}

/** Mostra o ajuste em uso no canal e abre a tela do equalizador. */
export function EqualizerButton({ channel, onOpen }: EqualizerButtonProps) {
  const presets = useEqualizerPresets();
  const current = presets.find((preset) => preset.id === channel.equalizer.preset);
  const name = current?.name ?? CUSTOM_LABEL;

  return (
    <button
      type="button"
      className={styles.root}
      aria-label={`Equalizador de ${channel.name}: ${name}`}
      title="Equalizador"
      onClick={onOpen}
    >
      <SlidersVertical size={16} aria-hidden="true" />
      <span className={styles.current}>{name}</span>
    </button>
  );
}
