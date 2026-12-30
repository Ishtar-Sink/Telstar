import { Headphones, Mic, Radio, VolumeX } from 'lucide-react';

import { useMixerActions } from '../../shared/backend-context';
import type { Level, Mix } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { MuteButton } from '../../shared/ui/mute-button';
import { Fader } from '../fader/fader';
import { MIX_TEXTS, SINGLE_MIX_HINTS } from './mixes';
import styles from './mix-column.module.css';

const ICONS = { monitor: Headphones, stream: Radio };
const SINGLE_MIX_ICONS = { monitor: Headphones, stream: Mic };

interface MixColumnProps {
  target: string;
  name: string;
  mix: Mix;
  level: Level;
  /** A única do canal: dispensa o nome da mixagem. */
  isSingle: boolean;
  /** O geral está mudo ou em 0%: nada deste canal sai nesta mixagem. */
  silenced: boolean;
}

/** Um controle e o mudo dele, para uma mixagem. */
export function MixColumn({ target, name, mix, level, isSingle, silenced }: MixColumnProps) {
  const { execute } = useMixerActions();
  const muted = useOptimisticValue(level.muted, (next) =>
    execute({ type: 'setMuted', target, mix, muted: next }),
  );
  const texts = isSingle
    ? { title: 'Volume', hint: SINGLE_MIX_HINTS[mix], label: name }
    : { ...MIX_TEXTS[mix], label: `${name} ${MIX_TEXTS[mix].suffix}` };
  const { label } = texts;
  const Icon = silenced ? VolumeX : (isSingle ? SINGLE_MIX_ICONS : ICONS)[mix];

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
        locked={level.locked}
        onVolumeChange={(volume) => execute({ type: 'setVolume', target, mix, volume })}
        onLockedChange={(locked) => void execute({ type: 'setVolumeLocked', target, mix, locked })}
      />
      <MuteButton label={label} muted={muted} className={styles.mute} />
    </div>
  );
}
