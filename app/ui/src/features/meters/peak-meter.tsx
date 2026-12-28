import { useEffect, useRef } from 'react';

import type { Mix } from '../../shared/contract';
import { useMeterPainter } from './meter-context';
import styles from './peak-meter.module.css';

/** Decorativo para leitores de tela: um nível que muda 30 vezes por segundo só atrapalha. */
export function PeakMeter({ target, mix }: { target: string; mix: Mix }) {
  const painter = useMeterPainter();
  const cover = useRef<HTMLSpanElement>(null);

  useEffect(
    () =>
      painter.register(target, mix, (height) => {
        if (cover.current) cover.current.style.transform = `scaleY(${1 - height})`;
      }),
    [painter, target, mix],
  );

  return (
    <span className={styles.root} aria-hidden="true">
      <span ref={cover} className={styles.cover} />
    </span>
  );
}
