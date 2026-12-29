import { Button, Dialog, TextField } from '@ishtar-sink/vega';
import { useId, useState, type FormEvent } from 'react';

import { ColorSetting } from '../../shared/ui/color-setting';
import styles from './channel-dialog.module.css';

export interface ChannelDraft {
  name: string;
  color: string;
}

interface ChannelDialogProps {
  title: string;
  confirmLabel: string;
  initial: ChannelDraft;
  onConfirm: (draft: ChannelDraft) => void;
  onClose: () => void;
}

/** Nome e cor, para criar ou editar um canal. */
export function ChannelDialog({ title, confirmLabel, initial, onConfirm, onClose }: ChannelDialogProps) {
  const formId = useId();
  const [name, setName] = useState(initial.name);
  const [color, setColor] = useState(initial.color);
  const [isNameMissing, setNameMissing] = useState(false);

  function submit(event: FormEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) {
      setNameMissing(true);
      return;
    }
    onConfirm({ name: trimmed, color });
    onClose();
  }

  return (
    <Dialog
      open
      title={title}
      className={styles.dialog}
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancelar</Button>
          <Button variant="primary" type="submit" form={formId}>
            {confirmLabel}
          </Button>
        </>
      }
    >
      <form id={formId} className={styles.form} onSubmit={submit}>
        <TextField
          label="Nome"
          value={name}
          maxLength={24}
          autoComplete="off"
          error={isNameMissing ? 'Informe um nome para o canal.' : undefined}
          onChange={(event) => {
            setName(event.target.value);
            setNameMissing(false);
          }}
        />
        <ColorSetting label="Cor" value={color} onChange={setColor} />
      </form>
    </Dialog>
  );
}
