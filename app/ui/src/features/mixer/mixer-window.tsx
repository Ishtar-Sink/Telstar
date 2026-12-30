import { LoadingState, Toast, ToastRegion } from '@ishtar-sink/vega';
import { useState } from 'react';

import type { MixerBackend } from '../../shared/backend';
import { MixerActionsContext } from '../../shared/backend-context';
import { ChannelDialog } from '../channels/channel-dialog';
import { suggestColor } from '../channels/new-channel-color';
import { EqualizerScreen } from '../equalizer/equalizer-screen';
import { EqualizerPresetsContext } from '../equalizer/presets';
import { MeterProvider } from '../meters/meter-context';
import { SettingsScreen, type SettingsSection } from '../settings/settings-screen';
import { FailureBanner } from '../setup/failure-banner';
import { SetupBanner } from '../setup/setup-banner';
import { isAudible, readFailures, readSetup } from '../setup/setup-progress';
import { findSurroundBlocker } from '../surround/surround-output';
import { useTheme } from '../theme/use-theme';
import { MixerBoard } from './mixer-board';
import styles from './mixer-window.module.css';
import { TopBar } from './top-bar';
import { useMixer } from './use-mixer';

/** O que ocupa a janela. */
type View = { name: 'mixer' } | { name: 'settings' } | { name: 'equalizer'; channel: string };

export function MixerWindow({ backend }: { backend: MixerBackend }) {
  const { state, devices, applications, presets, status, error, actions, refreshDevices } =
    useMixer(backend);
  const theme = useTheme();
  const [view, setView] = useState<View>({ name: 'mixer' });
  // A engrenagem volta à última seção vista.
  const [section, setSection] = useState<SettingsSection>('devices');
  const [isAddingChannel, setAddingChannel] = useState(false);

  if (!state) return <LoadingState label="Carregando o mixer" />;

  const failures = readFailures(status);
  // Sem a lista de dispositivos, não dá para dizer que falta um cabo.
  const setup = devices ? readSetup(devices, state) : null;
  const openSettings = (next: SettingsSection) => {
    setSection(next);
    setView({ name: 'settings' });
  };
  const openDevices = () => openSettings('devices');
  const openEqualizer = (channel: string) => setView({ name: 'equalizer', channel });
  const openMixer = () => setView({ name: 'mixer' });
  // O canal pode ser excluído com a tela dele aberta.
  const equalized =
    view.name === 'equalizer' && state.channels.find((channel) => channel.id === view.channel);

  return (
    <MixerActionsContext value={actions}>
      <EqualizerPresetsContext value={presets}>
        <MeterProvider backend={backend}>
          {view.name === 'settings' ? (
            <SettingsScreen
              section={section}
              onSectionChange={setSection}
              onBack={openMixer}
              state={state}
              devices={devices ?? []}
              status={status}
              theme={theme}
              refreshDevices={refreshDevices}
            />
          ) : equalized ? (
            <EqualizerScreen
              channel={equalized}
              channels={state.channels}
              surroundBlocker={findSurroundBlocker(state, devices ?? [])}
              onChannelChange={openEqualizer}
              onBack={openMixer}
            />
          ) : (
            <div className={styles.root}>
              <TopBar
                isRunning={isAudible(status)}
                streamerMode={state.streamerMode}
                onAddChannel={() => setAddingChannel(true)}
                onOpenSettings={() => setView({ name: 'settings' })}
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
                <MixerBoard
                  state={state}
                  applications={applications}
                  onOpenEqualizer={openEqualizer}
                  onOpenMicrophone={() => openSettings('microphone')}
                />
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
      </EqualizerPresetsContext>
    </MixerActionsContext>
  );
}
