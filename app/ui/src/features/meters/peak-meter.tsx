import { useEffect, useRef } from 'react';

import { useMeterPainter } from './meter-context';
import styles from './peak-meter.module.css';

interface PeakMeterProps {
  /** Chave de `mixMeter` ou de `applicationMeter`. */
  meter: string;
  orientation?: 'vertical' | 'horizontal';
}

/** Decorativo para leitores de tela: um nível que muda 30 vezes por segundo só atrapalha. */
export function PeakMeter({ meter, orientation = 'vertical' }: PeakMeterProps) {
  const painter = useMeterPainter();
  const cover = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    const scale = orientation === 'vertical' ? 'scaleY' : 'scaleX';
    return painter.register(meter, (height) => {
      if (cover.current) cover.current.style.transform = `${scale}(${1 - height})`;
    });
  }, [painter, meter, orientation]);

  return (
    <span className={styles.root} data-orientation={orientation} aria-hidden="true">
      <span ref={cover} className={styles.cover} />
    </span>
  );
}
