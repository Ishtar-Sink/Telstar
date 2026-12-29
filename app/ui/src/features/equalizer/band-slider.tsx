import { useId } from 'react';

import { MAX_BAND_DB } from '../../shared/contract';
import styles from './equalizer.module.css';

interface BandSliderProps {
  /** Em Hz. */
  frequency: number;
  /** Em dB. */
  gain: number;
  onChange: (gain: number) => void;
}

const gainFormat = new Intl.NumberFormat('pt-BR', {
  signDisplay: 'exceptZero',
  maximumFractionDigits: 1,
});

export function BandSlider({ frequency, gain, onChange }: BandSliderProps) {
  const id = useId();
  const [shown, spoken] =
    frequency < 1000
      ? [`${frequency}`, `${frequency} hertz`]
      : [`${frequency / 1000}k`, `${frequency / 1000} quilohertz`];

  return (
    <div className={styles.band}>
      <output htmlFor={id} className={styles.gain}>
        {gainFormat.format(gain)}
      </output>
      <input
        id={id}
        type="range"
        className={styles.slider}
        aria-label={spoken}
        aria-valuetext={`${gainFormat.format(gain)} decibéis`}
        min={-MAX_BAND_DB}
        max={MAX_BAND_DB}
        step={0.5}
        value={gain}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      <label htmlFor={id} className={styles.frequency}>
        {shown}
      </label>
    </div>
  );
}
