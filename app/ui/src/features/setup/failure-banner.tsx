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
      title={failures.length === 1 ? 'Um dispositivo parou' : 'Alguns dispositivos pararam'}
      action={<Button onClick={onOpenDevices}>Abrir Dispositivos</Button>}
    >
      {failures.map(({ title, detail }) => (
        <p key={title} className={styles.text}>
          <strong>{title}:</strong> {detail ?? 'Não está respondendo.'} Tentando de novo.
        </p>
      ))}
    </Callout>
  );
}
