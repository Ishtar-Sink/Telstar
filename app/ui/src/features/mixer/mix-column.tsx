import { Headphones, Radio, Volume2, VolumeX } from 'lucide-react';

import { useMixerActions } from '../../shared/backend-context';
import type { Level, Mix } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { Fader } from '../fader/fader';
import { MIX_TEXTS } from './mixes';
import styles from './mix-column.module.css';

const ICONS = { monitor: Headphones, stream: Radio };

interface MixColumnProps {
  target: string;
  name: string;
  mix: Mix;
  level: Level;
  locked: boolean;
  /** O geral está mudo ou em 0%: nada deste canal sai nesta mixagem. */
  silenced: boolean;
}

/** Um controle e o mudo dele, para uma mixagem. */
export function MixColumn({ target, name, mix, level, locked, silenced }: MixColumnProps) {
  const { execute } = useMixerActions();
  const muted = useOptimisticValue(level.muted, (next) =>
    execute({ type: 'setMuted', target, mix, muted: next }),
  );
  const texts = MIX_TEXTS[mix];
  const Icon = silenced ? VolumeX : ICONS[mix];
  const label = `${name} ${texts.suffix}`;

  return (
    <div className={styles.root} data-silenced={silenced || undefined}>
      <span
        className={styles.heading}
        title={silenced ? 'Sem saída: o Geral está mudo ou em 0%.' : texts.hint}
      >
        <Icon size={16} aria-hidden="true" />
        {texts.title}
      </span>
      <Fader
        label={label}
        target={target}
        mix={mix}
        volume={level.volume}
        muted={muted.value}
        locked={locked}
        onVolumeChange={(volume) => execute({ type: 'setVolume', target, mix, volume })}
      />
      <button
        type="button"
        className={styles.mute}
        aria-pressed={muted.value}
        aria-label={`Silenciar ${label}`}
        title={muted.value ? 'Reativar o som' : 'Silenciar'}
        onClick={() => muted.change(!muted.latest())}
      >
        {muted.value ? <VolumeX size={18} aria-hidden="true" /> : <Volume2 size={18} aria-hidden="true" />}
      </button>
    </div>
  );
}
