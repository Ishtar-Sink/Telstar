import { Button, Dialog, Tabs } from '@ishtar-sink/vega';
import { useEffect } from 'react';

import type { AudioDevice, EngineStatus, MixerState } from '../../shared/contract';
import type { ThemeControl } from '../theme/use-theme';
import { DeviceSettings } from './device-settings';
import { MicrophoneSettings } from './microphone-settings';
import { OverlaySettings } from './overlay-settings';
import styles from './settings.module.css';
import { SystemSettings } from './system-settings';

export type SettingsSection = 'devices' | 'microphone' | 'overlay' | 'system';

interface SettingsDialogProps {
  section: SettingsSection;
  onSectionChange: (section: SettingsSection) => void;
  onClose: () => void;
  state: MixerState;
  devices: AudioDevice[];
  status: EngineStatus | null;
  theme: ThemeControl;
  refreshDevices: () => void;
}

export function SettingsDialog({
  section,
  onSectionChange,
  onClose,
  state,
  devices,
  status,
  theme,
  refreshDevices,
}: SettingsDialogProps) {
  useEffect(refreshDevices, [refreshDevices]);

  return (
    <Dialog
      open
      closeOnBackdrop
      size="wide"
      className={styles.dialog}
      title="Configurações"
      onClose={onClose}
      actions={
        <Button variant="primary" onClick={onClose}>
          Pronto
        </Button>
      }
    >
      <Tabs
        label="Seções"
        value={section}
        onChange={(id) => onSectionChange(id as SettingsSection)}
        tabs={[
          {
            id: 'devices',
            label: 'Dispositivos',
            panel: <DeviceSettings chosen={state.devices} devices={devices} status={status} />,
          },
          {
            id: 'microphone',
            label: 'Microfone',
            panel: <MicrophoneSettings microphone={state.microphone} />,
          },
          {
            id: 'overlay',
            label: 'Sobreposição',
            panel: <OverlaySettings overlay={state.overlay} />,
          },
          {
            id: 'system',
            label: 'Sistema',
            panel: <SystemSettings behavior={state.behavior} theme={theme} />,
          },
        ]}
      />
    </Dialog>
  );
}
