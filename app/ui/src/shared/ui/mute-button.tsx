import { Volume2, VolumeX } from 'lucide-react';

import type { OptimisticValue } from '../hooks/use-optimistic-value';
import styles from './mute-button.module.css';

interface MuteButtonProps {
  /** Nome do que ele silencia, como "Chat na live". */
  label: string;
  muted: OptimisticValue<boolean>;
  className?: string;
}

export function MuteButton({ label, muted, className = '' }: MuteButtonProps) {
  const Icon = muted.value ? VolumeX : Volume2;
  return (
    <button
      type="button"
      className={`${styles.root} ${className}`}
      aria-pressed={muted.value}
      aria-label={`Silenciar ${label}`}
      title={muted.value ? 'Reativar o som' : 'Silenciar'}
      onClick={() => muted.change(!muted.latest())}
    >
      <Icon size={18} aria-hidden="true" />
    </button>
  );
}
