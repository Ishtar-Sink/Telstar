import type { MenuItem } from '@ishtar-sink/vega';
import { Undo2 } from 'lucide-react';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import { AnchoredMenu } from '../../shared/ui/anchored-menu';
import styles from './application-chip.module.css';
import { startApplicationDrag } from './application-drag';
import type { ChannelApplication } from './group-applications';

interface ApplicationChipProps {
  application: ChannelApplication;
  channelId: string;
  /** Canais que recebem programas. */
  destinations: Channel[];
}

/** Um programa: arrastável para outro canal, ou movido pelo menu que ele abre. */
export function ApplicationChip({ application, channelId, destinations }: ApplicationChipProps) {
  const { execute } = useMixerActions();
  const { executable, displayName, active, hasOwnRoute } = application;
  const route = (channel: string | null) =>
    void execute({ type: 'routeApplication', executable, channel });

  const items: MenuItem[] = destinations
    .filter((channel) => channel.id !== channelId)
    .map((channel) => ({
      id: channel.id,
      label: `Mover para ${channel.name}`,
      icon: <span className={styles.swatch} style={{ background: channel.color }} />,
      onSelect: () => route(channel.id),
    }));
  if (hasOwnRoute) {
    items.push({
      id: 'default-route',
      label: 'Voltar ao canal padrão',
      icon: <Undo2 size={16} />,
      onSelect: () => route(null),
    });
  }

  return (
    <AnchoredMenu
      className={styles.root}
      draggable={items.length > 0}
      onDragStart={(event) => startApplicationDrag(event, executable)}
      label={`${displayName}${active ? '' : ', sem som agora'}: mover para…`}
      title={`${displayName}: arraste ou clique para mover`}
      trigger={
        <>
          <span className={styles.dot} aria-hidden="true" />
          <span className={styles.name}>{displayName}</span>
        </>
      }
      triggerClassName={active ? styles.trigger : `${styles.trigger} ${styles.inactive}`}
      items={items}
    />
  );
}
