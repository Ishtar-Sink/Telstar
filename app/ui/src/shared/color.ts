import { contrastRatio } from '@ishtar-sink/vega';

const LIGHT_INK = '#ffffff';
const DARK_INK = '#000000';
/** Mínimo da WCAG para ícone e componente. */
const GRAPHIC_CONTRAST = 3;

/** Tinta legível sobre uma cor escolhida pelo usuário: branca, salvo quando ela some no fundo. */
export function inkOn(color: string): string {
  return contrastRatio(LIGHT_INK, color) >= GRAPHIC_CONTRAST ? LIGHT_INK : DARK_INK;
}
