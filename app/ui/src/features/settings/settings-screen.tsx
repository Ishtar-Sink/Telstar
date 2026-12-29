import { Tabs } from '@ishtar-sink/vega';
import { useEffect } from 'react';

import type { AudioDevice, EngineStatus, MixerState } from '../../shared/contract';
import { Screen } from '../../shared/ui/screen';
import { MicrophoneSettings } from '../microphone/microphone-settings';
import type { ThemeControl } from '../theme/use-theme';
import { DeviceSettings } from './device-settings';
import { OverlaySettings } from './overlay-settings';
import { SystemSettings } from './system-settings';

export type SettingsSection = 'devices' | 'microphone' | 'overlay' | 'system';

interface SettingsScreenProps {
  section: SettingsSection;
  onSectionChange: (section: SettingsSection) => void;
  onBack: () => void;
  state: MixerState;
  devices: AudioDevice[];
  status: EngineStatus | null;
  theme: ThemeControl;
  refreshDevices: () => void;
}

export function SettingsScreen({
  section,
  onSectionChange,
  onBack,
  state,
  devices,
  status,
  theme,
  refreshDevices,
}: SettingsScreenProps) {
  useEffect(refreshDevices, [refreshDevices]);

  return (
    <Screen title="Configurações" narrow onBack={onBack}>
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
            panel: (
              <MicrophoneSettings
                microphone={state.microphone}
                nvidiaFilter={status?.nvidiaFilter ?? 'installed'}
              />
            ),
          },
          {
            id: 'overlay',
            label: 'Avisos na tela',
            panel: <OverlaySettings overlay={state.overlay} />,
          },
          {
            id: 'system',
            label: 'Sistema',
            panel: <SystemSettings behavior={state.behavior} theme={theme} />,
          },
        ]}
      />
    </Screen>
  );
}
