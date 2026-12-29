import { IconButton, Tabs } from '@ishtar-sink/vega';
import { ArrowLeft } from 'lucide-react';
import { useEffect, useRef } from 'react';

import type { AudioDevice, EngineStatus, MixerState } from '../../shared/contract';
import { MicrophoneSettings } from '../microphone/microphone-settings';
import type { ThemeControl } from '../theme/use-theme';
import { DeviceSettings } from './device-settings';
import { OverlaySettings } from './overlay-settings';
import styles from './settings.module.css';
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

/** Ocupa a janela no lugar do mixer. */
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
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(refreshDevices, [refreshDevices]);
  // O botão que abriu a tela some com o mixer; sem isto, o teclado perderia o lugar.
  useEffect(() => title.current?.focus(), []);

  return (
    <div className={styles.screen}>
      <header className={styles.header}>
        <IconButton
          aria-label="Voltar ao mixer"
          title="Voltar ao mixer"
          icon={<ArrowLeft size={20} />}
          onClick={onBack}
        />
        <h1 ref={title} tabIndex={-1} className={styles.title}>
          Configurações
        </h1>
      </header>
      <main className={styles.content}>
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
      </main>
    </div>
  );
}
