import { Button, Dialog, TextField } from '@ishtar-sink/vega';
import { useId, useState, type FormEvent } from 'react';

interface RenameApplicationDialogProps {
  name: string;
  originalName: string;
  /** Recebe `null` para voltar ao nome original. */
  onConfirm: (name: string | null) => void;
  onClose: () => void;
}

export function RenameApplicationDialog({
  name,
  originalName,
  onConfirm,
  onClose,
}: RenameApplicationDialogProps) {
  const formId = useId();
  const [draft, setDraft] = useState(name);

  function submit(event: FormEvent) {
    event.preventDefault();
    const trimmed = draft.trim();
    if (trimmed !== name) onConfirm(trimmed === '' || trimmed === originalName ? null : trimmed);
    onClose();
  }

  return (
    <Dialog
      open
      title={`Renomear ${name}`}
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancelar</Button>
          <Button variant="primary" type="submit" form={formId}>
            Salvar
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={submit}>
        <TextField
          label="Nome"
          help={`O campo vazio restaura o nome original, “${originalName}”.`}
          value={draft}
          maxLength={40}
          autoComplete="off"
          onChange={(event) => setDraft(event.target.value)}
        />
      </form>
    </Dialog>
  );
}
