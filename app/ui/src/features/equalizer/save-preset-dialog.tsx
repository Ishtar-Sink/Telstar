import { Button, Dialog, TextField } from '@ishtar-sink/vega';
import { useId, useState, type FormEvent } from 'react';

interface SavePresetDialogProps {
  /** Nome sugerido: o do ajuste salvo de onde a curva partiu. */
  initialName: string;
  /** Nomes que o usuário já usou. */
  savedNames: string[];
  onConfirm: (name: string) => void;
  onClose: () => void;
}

export function SavePresetDialog({
  initialName,
  savedNames,
  onConfirm,
  onClose,
}: SavePresetDialogProps) {
  const formId = useId();
  const [draft, setDraft] = useState(initialName);
  const name = draft.trim();
  const replaces = savedNames.includes(name);

  function submit(event: FormEvent) {
    event.preventDefault();
    if (!name) return;
    onConfirm(name);
    onClose();
  }

  return (
    <Dialog
      open
      title="Salvar ajuste"
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancelar</Button>
          <Button variant="primary" type="submit" form={formId} disabled={!name}>
            {replaces ? 'Substituir' : 'Salvar'}
          </Button>
        </>
      }
    >
      <form id={formId} onSubmit={submit}>
        <TextField
          label="Nome"
          help={
            replaces
              ? `A curva atual substitui a de “${name}” em todos os canais que o usam.`
              : 'Fica disponível em todos os canais.'
          }
          value={draft}
          maxLength={24}
          autoComplete="off"
          onChange={(event) => setDraft(event.target.value)}
        />
      </form>
    </Dialog>
  );
}
