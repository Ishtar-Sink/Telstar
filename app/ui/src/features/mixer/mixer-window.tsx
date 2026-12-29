import { LoadingState, Toast, ToastRegion } from '@ishtar-sink/vega';
import { useState } from 'react';

import type { MixerBackend } from '../../shared/backend';
import { MixerActionsContext } from '../../shared/backend-context';
import { ChannelDialog } from '../channels/channel-dialog';
import { suggestColor } from '../channels/new-channel-color';
import { EqualizerPresetsContext } from '../equalizer/presets';
import { MeterProvider } from '../meters/meter-context';
import { SettingsScreen, type SettingsSection } from '../settings/settings-screen';
import { FailureBanner } from '../setup/failure-banner';
import { SetupBanner } from '../setup/setup-banner';
import { isAudible, readFailures, readSetup } from '../setup/setup-progress';
import { useTheme } from '../theme/use-theme';
import { MixerBoard } from './mixer-board';
import styles from './mixer-window.module.css';
import { TopBar } from './top-bar';
import { useMixer } from './use-mixer';

export function MixerWindow({ backend }: { backend: MixerBackend }) {
  const { state, devices, applications, presets, status, error, actions, refreshDevices } =
    useMixer(backend);
  const theme = useTheme();
  const [section, setSection] = useState<SettingsSection>('devices');
  const [screen, setScreen] = useState<'mixer' | 'settings'>('mixer');
  const [isAddingChannel, setAddingChannel] = useState(false);

  if (!state) return <LoadingState label="Abrindo o mixer" />;

  const failures = readFailures(status);
  // Sem a lista de dispositivos, não dá para dizer que falta um cabo.
  const setup = devices ? readSetup(devices, state.devices) : null;
  const openSettings = (next: SettingsSection) => {
    setSection(next);
    setScreen('settings');
  };
  const openDevices = () => openSettings('devices');

  return (
    <MixerActionsContext value={actions}>
      <MeterProvider backend={backend}>
        {screen === 'settings' ? (
          <SettingsScreen
            section={section}
            onSectionChange={setSection}
            onBack={() => setScreen('mixer')}
            state={state}
            devices={devices ?? []}
            status={status}
            theme={theme}
            refreshDevices={refreshDevices}
          />
        ) : (
          <div className={styles.root}>
            <TopBar
              isRunning={isAudible(status)}
              onAddChannel={() => setAddingChannel(true)}
              onOpenSettings={() => setScreen('settings')}
            />
            <main className={styles.main}>
              <div className={styles.banners}>
                {failures.length > 0 ? (
                  <FailureBanner failures={failures} onOpenDevices={openDevices} />
                ) : null}
                {setup && !setup.isComplete ? (
                  <SetupBanner progress={setup} onOpenDevices={openDevices} />
                ) : null}
              </div>
              <EqualizerPresetsContext value={presets}>
                <MixerBoard
                  state={state}
                  applications={applications}
                  onOpenMicrophone={() => openSettings('microphone')}
                />
              </EqualizerPresetsContext>
            </main>
          </div>
        )}
        {isAddingChannel ? (
          <ChannelDialog
            title="Novo canal"
            confirmLabel="Adicionar"
            initial={{ name: '', color: suggestColor(state.channels) }}
            onConfirm={(draft) => void actions.execute({ type: 'addChannel', ...draft })}
            onClose={() => setAddingChannel(false)}
          />
        ) : null}
        <ToastRegion>{error ? <Toast tone="danger">{error}</Toast> : null}</ToastRegion>
      </MeterProvider>
    </MixerActionsContext>
  );
}
