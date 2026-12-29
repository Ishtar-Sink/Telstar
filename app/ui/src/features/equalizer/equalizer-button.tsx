import { SlidersVertical } from 'lucide-react';
import { useState } from 'react';

import type { Channel } from '../../shared/contract';
import { EqualizerDialog } from './equalizer-dialog';
import styles from './equalizer.module.css';
import { CUSTOM_LABEL, useEqualizerPresets } from './presets';

/** Mostra o ajuste em uso no canal e abre o equalizador dele. */
export function EqualizerButton({ channel }: { channel: Channel }) {
  const [isOpen, setOpen] = useState(false);
  const presets = useEqualizerPresets();
  const current = presets.find((preset) => preset.id === channel.equalizer.preset);
  const name = current?.name ?? CUSTOM_LABEL;

  return (
    <>
      <button
        type="button"
        className={styles.trigger}
        aria-label={`Equalizador de ${channel.name}: ${name}`}
        title="Equalizador"
        onClick={() => setOpen(true)}
      >
        <SlidersVertical size={16} aria-hidden="true" />
        <span className={styles.current}>{name}</span>
      </button>
      {isOpen ? <EqualizerDialog channel={channel} onClose={() => setOpen(false)} /> : null}
    </>
  );
}
