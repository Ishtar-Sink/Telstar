import { useEffect, useRef } from 'react';

/** Repete a tarefa enquanto a janela está visível, sem empilhar chamadas lentas. */
export function usePolling(task: () => Promise<void>, intervalMs: number): void {
  const taskRef = useRef(task);
  useEffect(() => {
    taskRef.current = task;
  });

  useEffect(() => {
    let timer: number | undefined;
    let running = false;
    let stopped = false;

    async function tick() {
      window.clearTimeout(timer);
      if (running || stopped || document.hidden) return;
      running = true;
      const startedAt = performance.now();
      try {
        await taskRef.current();
      } catch {
        // Uma leitura perdida não importa: a próxima vem em seguida.
      }
      running = false;
      if (stopped) return;
      const elapsed = performance.now() - startedAt;
      timer = window.setTimeout(() => void tick(), Math.max(0, intervalMs - elapsed));
    }

    const onVisibility = () => void tick();
    document.addEventListener('visibilitychange', onVisibility);
    void tick();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  }, [intervalMs]);
}
