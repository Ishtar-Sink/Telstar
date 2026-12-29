import { useEffect, useRef, type KeyboardEvent, type PointerEvent } from 'react';

import type { OptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { createWheelAccumulator, RESET_VOLUME, volumeAt, volumeForKey } from './fader-steps';

/** Liga teclado, roda, arraste e duplo clique ao valor do controle, salvo se ele está bloqueado. */
export function useFaderGestures(
  { latest, change, hold, release }: OptimisticValue<number>,
  locked: boolean,
) {
  const slider = useRef<HTMLDivElement>(null);
  const thumb = useRef<HTMLSpanElement>(null);
  /** Distância entre o ponteiro e o centro do botão, para ele não pular ao ser agarrado. */
  const grabOffset = useRef<number | null>(null);

  useEffect(() => {
    const element = slider.current;
    if (!element || locked) return;
    const accumulate = createWheelAccumulator();
    const onWheel = (event: WheelEvent) => {
      if (event.shiftKey || Math.abs(event.deltaX) > Math.abs(event.deltaY)) return;
      event.preventDefault();
      const next = accumulate(event.deltaY, latest());
      if (next !== null && next !== latest()) change(next);
    };
    // O React registra a roda como passiva, e aí não daria para impedir a rolagem.
    element.addEventListener('wheel', onWheel, { passive: false });
    return () => element.removeEventListener('wheel', onWheel);
  }, [latest, change, locked]);

  function moveTo(pointerY: number) {
    const next = volumeAt(pointerY, slider.current!.getBoundingClientRect());
    if (next !== latest()) change(next);
  }

  function onPointerDown(event: PointerEvent<HTMLDivElement>) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture?.(event.pointerId);
    hold();
    if (thumb.current?.contains(event.target as Node)) {
      const box = thumb.current.getBoundingClientRect();
      grabOffset.current = event.clientY - (box.top + box.height / 2);
    } else {
      grabOffset.current = 0;
      moveTo(event.clientY);
    }
  }

  function onPointerMove(event: PointerEvent<HTMLDivElement>) {
    if (grabOffset.current !== null) moveTo(event.clientY - grabOffset.current);
  }

  function endDrag() {
    if (grabOffset.current === null) return;
    grabOffset.current = null;
    release();
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const next = volumeForKey(event.key, latest());
    if (next === null) return;
    event.preventDefault();
    if (next !== latest()) change(next);
  }

  return {
    slider,
    thumb,
    handlers: {
      ...(locked
        ? {}
        : {
            onKeyDown,
            onPointerDown,
            onPointerMove,
            onDoubleClick: () => change(RESET_VOLUME),
          }),
      // Soltar vale sempre: o bloqueio pode chegar no meio de um arraste.
      onPointerUp: endDrag,
      onPointerCancel: endDrag,
      onLostPointerCapture: endDrag,
    },
  };
}
