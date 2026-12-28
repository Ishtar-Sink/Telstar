import { useEffect, useState } from 'react';

import type { MixerBackend } from '../../shared/backend';
import type { LevelFeedback } from '../../shared/contract';

export const VISIBLE_MS = 1500;
export const FADE_MS = 250;

export interface VolumeOverlayState {
  feedback: LevelFeedback;
  isFading: boolean;
}

/** Mostra cada mudança, espera, esmaece e só então pede para esconder a janela. */
export function useVolumeOverlay(backend: MixerBackend): VolumeOverlayState | null {
  const [overlay, setOverlay] = useState<VolumeOverlayState | null>(null);

  useEffect(() => {
    let active = true;
    let unsubscribe = () => {};
    let timer: number | undefined;

    function show(feedback: LevelFeedback) {
      window.clearTimeout(timer);
      setOverlay({ feedback, isFading: false });
      timer = window.setTimeout(() => {
        setOverlay({ feedback, isFading: true });
        timer = window.setTimeout(hide, FADE_MS);
      }, VISIBLE_MS);
    }

    function hide() {
      setOverlay(null);
      void backend.hideVolumeOverlay();
    }

    void backend.onLevelFeedback(show).then((stop) => {
      if (active) unsubscribe = stop;
      else stop();
    });

    return () => {
      active = false;
      window.clearTimeout(timer);
      unsubscribe();
    };
  }, [backend]);

  return overlay;
}
