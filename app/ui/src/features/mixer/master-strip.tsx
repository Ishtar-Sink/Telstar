import { MASTER, type MixLevels } from '../../shared/contract';
import styles from './master-strip.module.css';
import { Strip } from './strip';

export function MasterStrip({ levels }: { levels: MixLevels }) {
  return (
    <Strip target={MASTER} name="Geral" levels={levels}>
      <p className={styles.note}>Volume final, aplicado sobre a soma dos canais.</p>
    </Strip>
  );
}
