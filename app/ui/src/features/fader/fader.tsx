import { Lock } from 'lucide-react';
import type { CSSProperties } from 'react';

import type { Mix } from '../../shared/contract';
import { percent } from '../../shared/format';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { mixMeter } from '../meters/meter-painter';
import { PeakMeter } from '../meters/peak-meter';
import styles from './fader.module.css';
import { useFaderGestures } from './use-fader-gestures';
import { LOCKED_HINT, useLockMenu } from './use-lock-menu';

export interface FaderProps {
  /** Nome lido por leitores de tela, como "Chat na live". */
  label: string;
  target: string;
  mix: Mix;
  volume: number;
  muted: boolean;
  /** Mostra o volume, mas não deixa mudar. */
  locked?: boolean;
  onVolumeChange: (volume: number) => Promise<void>;
  onLockedChange?: (locked: boolean) => void;
}

export function Fader({
  label,
  target,
  mix,
  volume,
  muted,
  locked = false,
  onVolumeChange,
  onLockedChange,
}: FaderProps) {
  const control = useOptimisticValue(volume, onVolumeChange);
  const { slider, thumb, handlers } = useFaderGestures(control, { locked });
  const { onContextMenu, menu } = useLockMenu(label, locked, onLockedChange);
  const shown = percent(control.value);

  return (
    <div className={styles.root} data-muted={muted || undefined} data-locked={locked || undefined}>
      <div className={styles.lane}>
        <div
          ref={slider}
          className={styles.slider}
          style={{ '--position': control.value } as CSSProperties}
          role="slider"
          tabIndex={0}
          aria-label={label}
          aria-readonly={locked}
          aria-orientation="vertical"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(control.value * 100)}
          aria-valuetext={muted ? `${shown}, mudo` : shown}
          title={locked ? LOCKED_HINT : 'Duplo clique restaura 70%'}
          onContextMenu={onContextMenu}
          {...handlers}
        >
          <span className={styles.track} />
          <span className={styles.fill} />
          <span ref={thumb} className={styles.thumb}>
            {locked ? <Lock size={12} aria-hidden="true" /> : null}
          </span>
        </div>
        <PeakMeter meter={mixMeter(target, mix)} />
      </div>
      <span className={styles.value} aria-hidden="true">
        {shown}
      </span>
      {menu}
    </div>
  );
}
