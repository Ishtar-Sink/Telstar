import { Lock } from 'lucide-react';
import type { CSSProperties } from 'react';

import { percent } from '../../shared/format';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { useFaderGestures } from '../fader/use-fader-gestures';
import { LOCKED_HINT, useLockMenu } from '../fader/use-lock-menu';
import { PeakMeter } from '../meters/peak-meter';
import styles from './volume-slider.module.css';

interface VolumeSliderProps {
  label: string;
  meter: string;
  volume: number;
  muted: boolean;
  locked: boolean;
  resetVolume: number;
  onVolumeChange: (volume: number) => Promise<void>;
  onLockedChange?: (locked: boolean) => void;
}

/** Controle deitado, com os mesmos gestos do controle do mixer. */
export function VolumeSlider({
  label,
  meter,
  volume,
  muted,
  locked,
  resetVolume,
  onVolumeChange,
  onLockedChange,
}: VolumeSliderProps) {
  const control = useOptimisticValue(volume, onVolumeChange);
  const { slider, thumb, handlers } = useFaderGestures(control, {
    locked,
    orientation: 'horizontal',
    resetVolume,
  });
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
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(control.value * 100)}
          aria-valuetext={muted ? `${shown}, mudo` : shown}
          title={locked ? LOCKED_HINT : `Duplo clique restaura ${percent(resetVolume)}`}
          onContextMenu={onContextMenu}
          {...handlers}
        >
          <span className={styles.track} />
          <span className={styles.fill} />
          <span ref={thumb} className={styles.thumb}>
            {locked ? <Lock size={10} aria-hidden="true" /> : null}
          </span>
        </div>
        <PeakMeter meter={meter} orientation="horizontal" />
      </div>
      <span className={styles.value} aria-hidden="true">
        {shown}
      </span>
      {menu}
    </div>
  );
}
