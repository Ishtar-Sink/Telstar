import { Badge, Button, IconButton } from '@ishtar-sink/vega';
import { Plus, Settings } from 'lucide-react';

import { PRODUCT_NAME } from '../../shared/product';
import styles from './top-bar.module.css';

interface TopBarProps {
  isRunning: boolean;
  onAddChannel: () => void;
  onOpenSettings: () => void;
}

export function TopBar({ isRunning, onAddChannel, onOpenSettings }: TopBarProps) {
  return (
    <header className={styles.root}>
      <h1 className={styles.name}>{PRODUCT_NAME}</h1>
      {isRunning ? <Badge tone="success">Áudio ativo</Badge> : null}
      <div className={styles.actions}>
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
