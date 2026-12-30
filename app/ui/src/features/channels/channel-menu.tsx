import { ConfirmDialog, type MenuItem } from '@ishtar-sink/vega';
import {
  ArrowLeft,
  ArrowRight,
  ChevronsDownUp,
  Ellipsis,
  Inbox,
  Lock,
  LockOpen,
  Pencil,
  Trash2,
} from 'lucide-react';
import { useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel, Mix } from '../../shared/contract';
import { AnchoredMenu } from '../../shared/ui/anchored-menu';
import { ChannelDialog, type ChannelDraft } from './channel-dialog';
import styles from './channel-menu.module.css';
import { neighborIndex } from './channel-order';

interface ChannelMenuProps {
  channel: Channel;
  channels: Channel[];
  mixes: readonly Mix[];
  isDefault: boolean;
  onOpenSound: () => void;
}

/** Tudo o que muda num canal, menos o nível do volume. */
export function ChannelMenu({
  channel,
  channels,
  mixes,
  isDefault,
  onOpenSound,
}: ChannelMenuProps) {
  const { execute } = useMixerActions();
  const [openDialog, setOpenDialog] = useState<'edit' | 'remove' | null>(null);
  const { id, name, color, levels } = channel;
  const locked = mixes.every((mix) => levels[mix].locked);
  const volumes = mixes.length === 1 ? 'volume' : 'os dois volumes';
  const close = () => setOpenDialog(null);

  const moveItem = (direction: -1 | 1): MenuItem[] => {
    const index = neighborIndex(channels, id, direction);
    if (index === null) return [];
    return [
      {
        id: direction < 0 ? 'left' : 'right',
        label: direction < 0 ? 'Mover para a esquerda' : 'Mover para a direita',
        icon: direction < 0 ? <ArrowLeft size={16} /> : <ArrowRight size={16} />,
        onSelect: () => void execute({ type: 'moveChannel', id, index }),
      },
    ];
  };

  const items: MenuItem[] = [
    {
      id: 'edit',
      label: 'Nome e cor…',
      icon: <Pencil size={16} />,
      onSelect: () => setOpenDialog('edit'),
    },
    {
      id: 'lock',
      label: `${locked ? 'Desbloquear' : 'Bloquear'} ${volumes}`,
      icon: locked ? <LockOpen size={16} /> : <Lock size={16} />,
      onSelect: () =>
        void execute({ type: 'setVolumeLocked', target: id, mix: 'both', locked: !locked }),
    },
    {
      id: 'leveling',
      label: 'Nivelar volume…',
      icon: <ChevronsDownUp size={16} />,
      onSelect: onOpenSound,
    },
    ...moveItem(-1),
    ...moveItem(1),
  ];
  // O canal padrão não pode ser removido: os programas novos ficariam sem destino.
  if (channel.kind === 'application' && !isDefault) {
    items.push(
      {
        id: 'default',
        label: 'Definir como canal padrão',
        icon: <Inbox size={16} />,
        onSelect: () => void execute({ type: 'setDefaultChannel', id }),
      },
      {
        id: 'remove',
        label: 'Remover canal…',
        icon: <Trash2 size={16} />,
        tone: 'danger',
        onSelect: () => setOpenDialog('remove'),
      },
    );
  }

  function saveChanges(draft: ChannelDraft) {
    if (draft.name === name && draft.color === color) return;
    void execute({ type: 'updateChannel', id, ...draft });
  }

  return (
    <>
      <AnchoredMenu
        label={`Opções de ${name}`}
        trigger={<Ellipsis size={18} aria-hidden="true" />}
        triggerClassName={styles.trigger}
        items={items}
      />
      {openDialog === 'edit' ? (
        <ChannelDialog
          title={`Editar ${name}`}
          confirmLabel="Salvar"
          initial={{ name, color }}
          onConfirm={saveChanges}
          onClose={close}
        />
      ) : null}
      <ConfirmDialog
        open={openDialog === 'remove'}
        title={`Remover ${name}?`}
        description="Os programas deste canal serão movidos para o canal padrão."
        confirmLabel="Remover"
        onCancel={close}
        onConfirm={() => {
          close();
          void execute({ type: 'removeChannel', id });
        }}
      />
    </>
  );
}
