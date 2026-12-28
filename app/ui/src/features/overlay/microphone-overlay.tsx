import { MicOff } from 'lucide-react';

import type { MixerBackend } from '../../shared/backend';
import { inkOn } from '../../shared/color';
import { useMixerState } from '../../shared/hooks/use-mixer-state';
import styles from './microphone-overlay.module.css';

/** O Rust mostra e esconde a janela; aqui só se desenha o aviso. */
export function MicrophoneOverlay({ backend }: { backend: MixerBackend }) {
  const state = useMixerState(backend);
  if (!state) return null;

  const { microphoneColor } = state.overlay;
  return (
    <div
      className={styles.root}
      style={{ background: microphoneColor, color: inkOn(microphoneColor) }}
      role="img"
      aria-label="Microfone mudo"
    >
      <MicOff size={24} />
    </div>
  );
}
