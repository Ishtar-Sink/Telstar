import { Badge, type BadgeTone } from '@ishtar-sink/vega';

import type { StreamHealth, StreamStatus } from '../../shared/contract';
import styles from './settings.module.css';

const HEALTH: Record<StreamHealth, { label: string; tone: BadgeTone }> = {
  unassigned: { label: 'Não configurado', tone: 'neutral' },
  running: { label: 'Ativo', tone: 'success' },
  failed: { label: 'Com falha', tone: 'danger' },
};

export function HealthBadge({ status }: { status: StreamStatus | undefined }) {
  const { label, tone } = HEALTH[status?.health ?? 'unassigned'];
  return (
    <Badge className={styles.health} tone={tone}>
      {label}
    </Badge>
  );
}
