import { MASTER, type Mix, type MixLevels } from '../../shared/contract';
import styles from './master-strip.module.css';
import { Strip } from './strip';

interface MasterStripProps {
  levels: MixLevels;
  mixes: readonly Mix[];
}

export function MasterStrip({ levels, mixes }: MasterStripProps) {
  return (
    <Strip target={MASTER} name="Geral" levels={levels} mixes={mixes}>
      <p className={styles.note}>Volume final, aplicado sobre a soma dos canais.</p>
    </Strip>
  );
}
