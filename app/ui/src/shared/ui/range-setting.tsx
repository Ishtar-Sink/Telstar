import { useId, type CSSProperties } from 'react';

import styles from './range-setting.module.css';

interface RangeSettingProps {
  label: string;
  help?: string;
  value: number;
  min: number;
  max: number;
  step: number;
  format: (value: number) => string;
  disabled?: boolean;
  onChange: (value: number) => void;
}

/** Controle deslizante das configurações; a Vega ainda não tem um. */
export function RangeSetting({
  label,
  help,
  value,
  min,
  max,
  step,
  format,
  disabled,
  onChange,
}: RangeSettingProps) {
  const id = useId();

  return (
    <div className={styles.root}>
      <div className={styles.header}>
        <label htmlFor={id}>{label}</label>
        <output htmlFor={id} className={styles.value}>
          {format(value)}
        </output>
      </div>
      <input
        id={id}
        type="range"
        className={styles.input}
        style={{ '--fill': (value - min) / (max - min) } as CSSProperties}
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        aria-valuetext={format(value)}
        aria-describedby={help ? `${id}-help` : undefined}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      {help ? (
        <p id={`${id}-help`} className={styles.help}>
          {help}
        </p>
      ) : null}
    </div>
  );
}
