import { MixerWindow } from './features/mixer/mixer-window';
import { MicrophoneOverlay } from './features/overlay/microphone-overlay';
import { VolumeOverlay } from './features/overlay/volume-overlay';
import { PanelWindow } from './features/panel/panel-window';
import type { MixerBackend } from './shared/backend';
import type { WindowLabel } from './shared/window-label';

/** As janelas carregam o mesmo pacote; o rótulo escolhe a tela. */
export function App({ label, backend }: { label: WindowLabel; backend: MixerBackend }) {
  switch (label) {
    case 'panel':
      return <PanelWindow backend={backend} />;
    case 'overlay-volume':
      return <VolumeOverlay backend={backend} />;
    case 'overlay-microphone':
      return <MicrophoneOverlay backend={backend} />;
    case 'main':
      return <MixerWindow backend={backend} />;
  }
}
