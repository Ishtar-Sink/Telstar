import { Headphones, Radio } from 'lucide-react';
import type { CSSProperties } from 'react';

import type { MixerBackend } from '../../shared/backend';
import { percent } from '../../shared/format';
import { FADE_MS, useVolumeOverlay } from './use-volume-overlay';
import styles from './volume-overlay.module.css';

const ICON_SIZE = 15;

export function VolumeOverlay({ backend }: { backend: MixerBackend }) {
  const overlay = useVolumeOverlay(backend);
  if (!overlay) return null;

  const { label, mixes, volume, muted, color } = overlay.feedback;
  const style = {
    '--channel-color': muted ? 'var(--text-faint)' : color,
    '--volume': volume,
    '--fade': `${FADE_MS}ms`,
  } as CSSProperties;

  return (
    <div className={styles.card} style={style} data-fading={overlay.isFading || undefined}>
      <div className={styles.row}>
        <span className={styles.label}>{label}</span>
        {mixes.length > 0 ? (
          <>
            <Headphones
              className={styles.icon}
              size={ICON_SIZE}
              data-lit={mixes.includes('monitor')}
            />
            <Radio className={styles.icon} size={ICON_SIZE} data-lit={mixes.includes('stream')} />
          </>
        ) : null}
        <span className={styles.value}>{muted ? 'Mudo' : percent(volume)}</span>
      </div>
      <div className={styles.bar}>
        <span className={styles.fill} />
      </div>
    </div>
  );
}
