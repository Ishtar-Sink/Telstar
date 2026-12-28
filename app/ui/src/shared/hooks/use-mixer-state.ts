import { useEffect, useState } from 'react';

import type { MixerBackend } from '../backend';
import type { MixerState } from '../contract';

/**
 * O evento é a única fonte das mudanças: a resposta de `execute` pode chegar depois de um
 * evento mais novo e trazer de volta um estado velho.
 */
export function useMixerState(backend: MixerBackend): MixerState | null {
  const [state, setState] = useState<MixerState | null>(null);

  useEffect(() => {
    let active = true;
    let unsubscribe = () => {};
    let hasEvent = false;

    async function connect() {
      const stop = await backend.onState((next) => {
        hasEvent = true;
        if (active) setState(next);
      });
      if (!active) {
        stop();
        return;
      }
      unsubscribe = stop;
      const initial = await backend.getState();
      if (active && !hasEvent) setState(initial);
    }

    void connect();
    return () => {
      active = false;
      unsubscribe();
    };
  }, [backend]);

  return state;
}
