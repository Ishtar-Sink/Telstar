import { useCallback, useEffect, useRef, useState } from 'react';

import { createLatestSender, type LatestSender } from '../latest-sender';

/** O estado novo chega por evento, logo depois da resposta do comando. */
const SETTLE_MS = 250;

export interface OptimisticValue<T> {
  value: T;
  /** Valor mais recente, já com o que ainda não foi desenhado. */
  latest: () => T;
  change: (value: T) => void;
  /** Mantém o valor local enquanto o usuário segura o controle. */
  hold: () => void;
  release: () => void;
}

/**
 * Mostra na hora o valor escolhido e o envia em segundo plano. O valor de fora só volta a
 * mandar quando não há gesto nem envio em andamento.
 */
export function useOptimisticValue<T>(
  external: T,
  send: (value: T) => Promise<unknown>,
): OptimisticValue<T> {
  const [local, setLocal] = useState<{ value: T } | null>(null);
  const localRef = useRef<{ value: T } | null>(null);
  const externalRef = useRef(external);
  const sendRef = useRef(send);
  const held = useRef(false);
  const timer = useRef<number | undefined>(undefined);
  const sender = useRef<LatestSender<T> | null>(null);

  useEffect(() => {
    externalRef.current = external;
    sendRef.current = send;
  });

  const settle = useCallback(() => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      if (held.current || !(sender.current?.isIdle() ?? true)) return;
      localRef.current = null;
      setLocal(null);
    }, SETTLE_MS);
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const latest = useCallback(
    () => (localRef.current ? localRef.current.value : externalRef.current),
    [],
  );

  const change = useCallback(
    (value: T) => {
      sender.current ??= createLatestSender((next: T) => sendRef.current(next), settle);
      localRef.current = { value };
      setLocal(localRef.current);
      sender.current.push(value);
    },
    [settle],
  );

  const hold = useCallback(() => {
    held.current = true;
    localRef.current ??= { value: externalRef.current };
    setLocal(localRef.current);
  }, []);

  const release = useCallback(() => {
    held.current = false;
    settle();
  }, [settle]);

  return { value: local ? local.value : external, latest, change, hold, release };
}
