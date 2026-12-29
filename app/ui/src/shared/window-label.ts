import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export type WindowLabel = 'main' | 'panel' | 'overlay-volume' | 'overlay-microphone';

const LABELS: readonly WindowLabel[] = ['main', 'panel', 'overlay-volume', 'overlay-microphone'];

/** No navegador, `?window=overlay-volume` abre a tela de outra janela. */
export function currentWindowLabel(): WindowLabel {
  const label = isTauri()
    ? getCurrentWindow().label
    : new URLSearchParams(window.location.search).get('window');
  return LABELS.find((known) => known === label) ?? 'main';
}
