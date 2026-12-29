import type { CSSProperties } from 'react';

import { clamp } from '../../shared/format';
import styles from './microphone.module.css';

/** Mesma faixa do controle do gate, para os dois se lerem na mesma régua. */
export const LEVEL_RANGE_DB = { min: -70, max: -10 };

const position = (db: number) =>
  clamp((db - LEVEL_RANGE_DB.min) / (LEVEL_RANGE_DB.max - LEVEL_RANGE_DB.min), 0, 1);

interface VoiceLevelProps {
  /** Linear, de 0 a 1. */
  level: number;
  isOpen: boolean;
  /** Ausente com o gate desligado. */
  thresholdDb?: number;
}

/** O volume da voz agora e o ponto em que o microfone abre. */
export function VoiceLevel({ level, isOpen, thresholdDb }: VoiceLevelProps) {
  return (
    <div className={styles.voice}>
      <div className={styles.voiceHeader}>
        <span>Sua voz agora</span>
        <span data-open={isOpen || undefined} className={styles.gateState}>
          {isOpen ? 'Passando' : 'Silenciada'}
        </span>
      </div>
      <div
        className={styles.voiceTrack}
        data-open={isOpen || undefined}
        style={{ '--level': position(20 * Math.log10(level)) } as CSSProperties}
        aria-hidden="true"
      >
        <span className={styles.voiceFill} />
        {thresholdDb === undefined ? null : (
          <span
            className={styles.threshold}
            style={{ '--threshold': position(thresholdDb) } as CSSProperties}
          />
        )}
      </div>
    </div>
  );
}
