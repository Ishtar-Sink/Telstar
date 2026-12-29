import { useEffect, useRef, type RefObject } from 'react';

import type { MixerBackend } from '../../shared/backend';

/** Ajusta a janela à altura do conteúdo e a fecha com Esc. */
export function usePanelWindow(backend: MixerBackend): RefObject<HTMLDivElement | null> {
  const content = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = content.current!;
    const observer = new ResizeObserver(() => {
      void backend.resizePanel(Math.ceil(element.getBoundingClientRect().height));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [backend]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') void backend.hidePanel();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [backend]);

  return content;
}
