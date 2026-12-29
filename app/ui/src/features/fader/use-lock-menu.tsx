import { Lock, LockOpen } from 'lucide-react';

import { useContextMenu } from '../../shared/ui/context-menu';

export const LOCKED_HINT = 'Volume bloqueado. Clique com o botão direito para desbloquear.';

/** Botão direito no controle: bloqueia ou libera o volume. Sem `onLockedChange`, não há menu. */
export function useLockMenu(
  label: string,
  locked: boolean,
  onLockedChange?: (locked: boolean) => void,
) {
  const item = {
    id: 'lock',
    label: locked ? 'Desbloquear volume' : 'Bloquear volume',
    icon: locked ? <LockOpen size={16} /> : <Lock size={16} />,
    onSelect: () => onLockedChange?.(!locked),
  };
  return useContextMenu(`Opções de ${label}`, onLockedChange ? [item] : []);
}
