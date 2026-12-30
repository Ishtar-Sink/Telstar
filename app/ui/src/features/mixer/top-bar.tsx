import { Badge, Button, IconButton, Switch } from '@ishtar-sink/vega';
import { Plus, Settings } from 'lucide-react';

import { useMixerActions } from '../../shared/backend-context';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { PRODUCT_NAME } from '../../shared/product';
import styles from './top-bar.module.css';

interface TopBarProps {
  isRunning: boolean;
  streamerMode: boolean;
  onAddChannel: () => void;
  onOpenSettings: () => void;
}

export function TopBar({ isRunning, streamerMode, onAddChannel, onOpenSettings }: TopBarProps) {
  const { execute } = useMixerActions();
  const mode = useOptimisticValue(streamerMode, (enabled) =>
    execute({ type: 'setStreamerMode', enabled }),
  );

  return (
    <header className={styles.root}>
      <h1 className={styles.name}>{PRODUCT_NAME}</h1>
      {isRunning ? <Badge tone="success">Áudio ativo</Badge> : null}
      <div className={styles.actions}>
        <span className={styles.mode} title="Separa o que você ouve do que vai para a transmissão">
          <Switch label="Modo streamer" checked={mode.value} onCheckedChange={mode.change} />
        </span>
        <Button variant="ghost" icon={<Plus size={16} />} onClick={onAddChannel}>
          Adicionar canal
        </Button>
        <IconButton
          aria-label="Configurações"
          title="Configurações"
          icon={<Settings size={20} />}
          onClick={onOpenSettings}
        />
      </div>
    </header>
  );
}
