import { Button, Callout } from '@ishtar-sink/vega';

import styles from './setup-banner.module.css';
import type { StreamFailure } from './setup-progress';

interface FailureBannerProps {
  failures: StreamFailure[];
  onOpenDevices: () => void;
}

export function FailureBanner({ failures, onOpenDevices }: FailureBannerProps) {
  return (
    <Callout
      tone="danger"
      live="polite"
      title={failures.length === 1 ? 'Falha em um dispositivo' : 'Falha em mais de um dispositivo'}
      action={<Button onClick={onOpenDevices}>Abrir Dispositivos</Button>}
    >
      {failures.map(({ title, detail }) => (
        <p key={title} className={styles.text}>
          <strong>{title}:</strong> {detail ?? 'Sem resposta.'} Tentando reconectar.
        </p>
      ))}
    </Callout>
  );
}
