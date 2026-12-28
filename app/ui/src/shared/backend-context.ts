import { createContext, useContext } from 'react';

import type { MixerBackend } from './backend';
import type { Command } from './contract';

export interface MixerActions {
  backend: MixerBackend;
  /** Envia o comando e avisa o usuário se ele falhar; a promessa nunca rejeita. */
  execute: (command: Command) => Promise<void>;
}

export const MixerActionsContext = createContext<MixerActions | null>(null);

export function useMixerActions(): MixerActions {
  const actions = useContext(MixerActionsContext);
  if (!actions) throw new Error('useMixerActions precisa do MixerActionsContext');
  return actions;
}
