import { useCallback, useEffect, useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { MicrophoneTestAction, MicrophoneTestStatus } from '../../shared/contract';
import { usePolling } from '../../shared/hooks/use-polling';

const POLL_MS = 60;

/** Acompanha o teste do microfone enquanto a tela está aberta e o encerra ao sair dela. */
export function useMicrophoneTest() {
  const { backend } = useMixerActions();
  const [status, setStatus] = useState<MicrophoneTestStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  usePolling(
    useCallback(async () => setStatus(await backend.getMicrophoneTest()), [backend]),
    POLL_MS,
  );
  useEffect(
    () => () => {
      // Com o app encerrando não há a quem avisar, e o motor já para sozinho.
      backend.controlMicrophoneTest({ type: 'stop' }).catch(() => {});
    },
    [backend],
  );

  const control = useCallback(
    (action: MicrophoneTestAction) => {
      setError(null);
      backend
        .controlMicrophoneTest(action)
        .catch((reason) => setError(reason instanceof Error ? reason.message : String(reason)));
    },
    [backend],
  );

  return { status, error, control };
}
