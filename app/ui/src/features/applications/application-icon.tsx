import { AppWindow, Bell } from 'lucide-react';
import { useEffect, useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import { SYSTEM_SOUNDS } from '../../shared/contract';
import styles from './application-icon.module.css';

/** Ícone do executável, ou um genérico enquanto ele carrega ou quando não existe. */
export function ApplicationIcon({ executable }: { executable: string }) {
  const { backend } = useMixerActions();
  const [address, setAddress] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    backend.getApplicationIcon(executable).then(
      (next) => active && setAddress(next),
      () => active && setAddress(null),
    );
    return () => {
      active = false;
    };
  }, [backend, executable]);

  if (address) return <img className={styles.root} src={address} alt="" draggable={false} />;
  const Fallback = executable === SYSTEM_SOUNDS ? Bell : AppWindow;
  return (
    <span className={styles.root} aria-hidden="true">
      <Fallback size={20} />
    </span>
  );
}
