import type { CSSProperties, ReactNode } from 'react';

import type { Level } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { MuteButton } from '../../shared/ui/mute-button';
import { VolumeSlider } from './volume-slider';
import styles from './volume-row.module.css';

interface VolumeRowProps {
  icon: ReactNode;
  name: string;
  /** Complemento ao lado do nome, como o dispositivo de saída. */
  detail?: string;
  level: Level;
  /** Chave do medidor. */
  meter: string;
  color?: string;
  isTitle?: boolean;
  /** Um volume acima deste na cadeia está mudo ou em 0%. */
  silenced?: boolean;
  /** Volume que o duplo clique restaura. */
  resetVolume: number;
  onVolumeChange: (volume: number) => Promise<void>;
  onMutedChange: (muted: boolean) => Promise<void>;
  /** Sem ele, o volume não pode ser bloqueado. */
  onLockedChange?: (locked: boolean) => void;
}

/** Uma linha do painel: o geral, um canal ou um programa. */
export function VolumeRow({
  icon,
  name,
  detail,
  level,
  meter,
  color,
  isTitle = false,
  silenced = false,
  resetVolume,
  onVolumeChange,
  onMutedChange,
  onLockedChange,
}: VolumeRowProps) {
  const muted = useOptimisticValue(level.muted, onMutedChange);
  const Name = isTitle ? 'h2' : 'span';

  return (
    <div
      className={styles.root}
      style={color ? ({ '--channel-color': color } as CSSProperties) : undefined}
      data-title={isTitle || undefined}
      data-silenced={silenced || undefined}
      title={silenced ? 'Sem saída: o Geral ou o canal está mudo ou em 0%.' : undefined}
    >
      <span className={styles.icon}>{icon}</span>
      <div className={styles.control}>
        <div className={styles.names}>
          <Name className={styles.name} title={name}>
            {name}
          </Name>
          {detail ? (
            <span className={styles.detail} title={detail}>
              {detail}
            </span>
          ) : null}
        </div>
        <VolumeSlider
          label={name}
          meter={meter}
          volume={level.volume}
          muted={muted.value}
          locked={level.locked}
          resetVolume={resetVolume}
          onVolumeChange={onVolumeChange}
          onLockedChange={onLockedChange}
        />
      </div>
      <MuteButton label={name} muted={muted} />
    </div>
  );
}
