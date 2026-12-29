import type { MenuItem } from '@ishtar-sink/vega';
import { Pencil, Undo2 } from 'lucide-react';
import { useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import { percent } from '../../shared/format';
import { AnchoredMenu } from '../../shared/ui/anchored-menu';
import styles from './application-chip.module.css';
import { startApplicationDrag } from './application-drag';
import type { ChannelApplication } from './group-applications';
import { RenameApplicationDialog } from './rename-application-dialog';

interface ApplicationChipProps {
  application: ChannelApplication;
  channelId: string;
  /** Canais que recebem programas. */
  destinations: Channel[];
}

/** Um programa: arrastável para outro canal, ou movido e renomeado pelo menu que ele abre. */
export function ApplicationChip({ application, channelId, destinations }: ApplicationChipProps) {
  const { execute } = useMixerActions();
  const [isRenaming, setRenaming] = useState(false);
  const { executable, displayName, originalName, active, hasOwnRoute, level } = application;
  const volume = level.muted ? 'Mudo' : level.volume < 1 ? percent(level.volume) : null;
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

  const canMove = items.length > 0;
  items.push({
    id: 'rename',
    label: 'Renomear…',
    icon: <Pencil size={16} />,
    onSelect: () => setRenaming(true),
  });

  return (
    <>
      <AnchoredMenu
        className={styles.root}
        draggable={canMove}
        onDragStart={(event) => startApplicationDrag(event, executable)}
        label={`${displayName}${active ? '' : ', sem som agora'}${volume ? `, ${volume}` : ''}: opções`}
        title={`${displayName}: arraste para outro canal ou clique para ver as opções`}
        trigger={
          <>
            <span className={styles.dot} aria-hidden="true" />
            <span className={styles.name}>{displayName}</span>
            {volume ? <span className={styles.volume}>{volume}</span> : null}
          </>
        }
        triggerClassName={active ? styles.trigger : `${styles.trigger} ${styles.inactive}`}
        items={items}
      />
      {isRenaming ? (
        <RenameApplicationDialog
          name={displayName}
          originalName={originalName}
          onConfirm={(name) => void execute({ type: 'renameApplication', executable, name })}
          onClose={() => setRenaming(false)}
        />
      ) : null}
    </>
  );
}
