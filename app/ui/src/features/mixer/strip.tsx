import type { ComponentPropsWithRef, CSSProperties, ReactNode } from 'react';

import type { Mix, MixLevels } from '../../shared/contract';
import { ChannelIcon } from '../channels/channel-icon';
import { MixColumn } from './mix-column';
import { isSilent } from './mixes';
import styles from './strip.module.css';

interface StripProps extends Omit<ComponentPropsWithRef<'section'>, 'color'> {
  target: string;
  name: string;
  /** Sem cor, a faixa usa a da marca. */
  color?: string;
  levels: MixLevels;
  mixes: readonly Mix[];
  /** Níveis do geral, que pode calar o canal. */
  master?: MixLevels;
  menu?: ReactNode;
  equalizer?: ReactNode;
  /** Destaque de quem pode receber o programa arrastado. */
  isDropTarget?: boolean;
  /** Rodapé da faixa. */
  children: ReactNode;
}

/** Faixa vertical: identificação, um controle por mixagem e um rodapé próprio de cada tipo. */
export function Strip({
  target,
  name,
  color,
  levels,
  mixes,
  master,
  menu,
  equalizer,
  isDropTarget = false,
  children,
  ...rest
}: StripProps) {
  return (
    <section
      {...rest}
      className={styles.root}
      style={{ '--channel-color': color ?? 'var(--primary)' } as CSSProperties}
      aria-label={name}
      data-drop-target={isDropTarget || undefined}
    >
      <header className={styles.header}>
        <ChannelIcon id={target} color={color} />
        <h2 className={styles.name} title={name}>
          {name}
        </h2>
        {menu}
      </header>
      <div className={styles.mixes}>
        {mixes.map((mix) => (
          <MixColumn
            key={mix}
            target={target}
            name={name}
            mix={mix}
            level={levels[mix]}
            isSingle={mixes.length === 1}
            silenced={master !== undefined && isSilent(master[mix])}
          />
        ))}
      </div>
      <div className={styles.equalizer}>{equalizer}</div>
      <div className={styles.footer}>{children}</div>
    </section>
  );
}
