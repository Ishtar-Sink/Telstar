import { Callout, IconButton, LoadingState, Toast, ToastRegion } from '@ishtar-sink/vega';
import { Maximize2 } from 'lucide-react';

import type { MixerBackend } from '../../shared/backend';
import { MixerActionsContext } from '../../shared/backend-context';
import type { EngineStatus } from '../../shared/contract';
import { PRODUCT_NAME } from '../../shared/product';
import { MeterProvider } from '../meters/meter-context';
import { useMixer } from '../mixer/use-mixer';
import { isAudible, readFailures } from '../setup/setup-progress';
import { useTheme } from '../theme/use-theme';
import { PanelVolumes } from './panel-volumes';
import styles from './panel.module.css';
import { usePanelWindow } from './use-panel-window';

/** Os volumes ao lado do relógio, abertos por um clique no ícone da bandeja. */
export function PanelWindow({ backend }: { backend: MixerBackend }) {
  const { state, devices, applications, status, error, actions } = useMixer(backend);
  const content = usePanelWindow(backend);
  useTheme();
  const notice = readNotice(status);

  return (
    <MixerActionsContext value={actions}>
      <MeterProvider backend={backend}>
        <div className={styles.root}>
          <div ref={content} className={styles.content}>
            <header className={styles.header}>
              <h1 className={styles.product}>{PRODUCT_NAME}</h1>
              <IconButton
                aria-label={`Abrir o ${PRODUCT_NAME}`}
                title={`Abrir o ${PRODUCT_NAME}`}
                icon={<Maximize2 size={18} />}
                onClick={() => void backend.openMixer()}
              />
            </header>
            {notice ? (
              <div className={styles.notice}>
                <Callout tone="danger" live="polite" title={notice.title}>
                  {notice.detail}
                </Callout>
              </div>
            ) : null}
            {state ? (
              <PanelVolumes state={state} devices={devices ?? []} applications={applications} />
            ) : (
              <LoadingState label="Carregando os volumes" />
            )}
          </div>
        </div>
        <ToastRegion>{error ? <Toast tone="danger">{error}</Toast> : null}</ToastRegion>
      </MeterProvider>
    </MixerActionsContext>
  );
}

function readNotice(status: EngineStatus | null): { title: string; detail: string } | null {
  const [failure] = readFailures(status);
  if (failure) {
    return { title: `Falha: ${failure.title}`, detail: failure.detail ?? 'Sem resposta.' };
  }
  if (!status || isAudible(status)) return null;
  return {
    title: 'Configuração incompleta',
    detail: `Abra o ${PRODUCT_NAME} e escolha os dispositivos de áudio.`,
  };
}
