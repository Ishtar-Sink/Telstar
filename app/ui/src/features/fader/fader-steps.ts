import { clamp } from '../../shared/format';

export const RESET_VOLUME = 0.7;
const STEP = 0.01;
const PAGE_STEP = 0.1;
/** Um clique da roda (100 px) move 2%. */
const WHEEL_PIXELS_PER_STEP = 50;

function snap(volume: number): number {
  return Math.round(clamp(volume, 0, 1) * 100) / 100;
}

/** Volume pedido por uma tecla, ou `null` quando ela não é do controle. */
export function volumeForKey(key: string, volume: number): number | null {
  switch (key) {
    case 'ArrowUp':
    case 'ArrowRight':
      return snap(volume + STEP);
    case 'ArrowDown':
    case 'ArrowLeft':
      return snap(volume - STEP);
    case 'PageUp':
      return snap(volume + PAGE_STEP);
    case 'PageDown':
      return snap(volume - PAGE_STEP);
    case 'Home':
      return 0;
    case 'End':
      return 1;
    default:
      return null;
  }
}

/** Junta os movimentos pequenos do touchpad até valerem um passo inteiro. */
export function createWheelAccumulator(): (deltaY: number, volume: number) => number | null {
  let pixels = 0;
  return (deltaY, volume) => {
    pixels -= deltaY;
    const steps = Math.trunc(pixels / WHEEL_PIXELS_PER_STEP);
    if (steps === 0) return null;
    pixels -= steps * WHEEL_PIXELS_PER_STEP;
    return snap(volume + steps * STEP);
  };
}

/**
 * Volume na posição do ponteiro, numa trilha que vai de `start` (0%) a `end` (100%). Três casas
 * bastam para um arraste sem degraus.
 */
export function volumeAt(pointer: number, { start, end }: { start: number; end: number }): number {
  if (start === end) return 0;
  const volume = (pointer - start) / (end - start);
  return Math.round(clamp(volume, 0, 1) * 1000) / 1000;
}
