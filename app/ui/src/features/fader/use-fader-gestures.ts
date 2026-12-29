import { useEffect, useRef, type KeyboardEvent, type PointerEvent } from 'react';

import type { OptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { createWheelAccumulator, RESET_VOLUME, volumeAt, volumeForKey } from './fader-steps';

interface GestureOptions {
  locked: boolean;
  orientation?: 'vertical' | 'horizontal';
  /** Volume que o duplo clique restaura. */
  resetVolume?: number;
}

/** Liga teclado, roda, arraste e duplo clique ao valor do controle, salvo se ele está bloqueado. */
export function useFaderGestures(
  { latest, change, hold, release }: OptimisticValue<number>,
  { locked, orientation = 'vertical', resetVolume = RESET_VOLUME }: GestureOptions,
) {
  const isVertical = orientation === 'vertical';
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

  const pointerAt = (event: PointerEvent) => (isVertical ? event.clientY : event.clientX);

  function moveTo(pointer: number) {
    const { top, height, left, width } = slider.current!.getBoundingClientRect();
    const track = isVertical
      ? { start: top + height, end: top }
      : { start: left, end: left + width };
    const next = volumeAt(pointer, track);
    if (next !== latest()) change(next);
  }

  function onPointerDown(event: PointerEvent<HTMLDivElement>) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture?.(event.pointerId);
    hold();
    if (thumb.current?.contains(event.target as Node)) {
      const box = thumb.current.getBoundingClientRect();
      const center = isVertical ? box.top + box.height / 2 : box.left + box.width / 2;
      grabOffset.current = pointerAt(event) - center;
    } else {
      grabOffset.current = 0;
      moveTo(pointerAt(event));
    }
  }

  function onPointerMove(event: PointerEvent<HTMLDivElement>) {
    if (grabOffset.current !== null) moveTo(pointerAt(event) - grabOffset.current);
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
            onDoubleClick: () => change(resetVolume),
          }),
      // Soltar vale sempre: o bloqueio pode chegar no meio de um arraste.
      onPointerUp: endDrag,
      onPointerCancel: endDrag,
      onLostPointerCapture: endDrag,
    },
  };
}
