import { useState, type CSSProperties, type PointerEvent } from 'react';

import { BAND_FREQUENCIES, MAX_BAND_DB } from '../../shared/contract';
import { clamp } from '../../shared/format';
import styles from './band-editor.module.css';

const STEP_DB = 0.5;
const COUNT = BAND_FREQUENCIES.length;
/** A escala mostra só as oitavas, a cada três faixas; todos os números não caberiam. */
const isOctave = (index: number) => index % 3 === 2;

/** Linhas da grade, em dB. */
const GRID_DB = [12, 6, 0, -6, -12];
/** Quantas faixas cada região ocupa: até 200 Hz, até 3,15 kHz e o resto. */
const REGIONS = [
  { label: 'Graves', bands: 11 },
  { label: 'Médios', bands: 12 },
  { label: 'Agudos', bands: 8 },
];

const number = new Intl.NumberFormat('pt-BR');
const gainFormat = new Intl.NumberFormat('pt-BR', {
  signDisplay: 'exceptZero',
  maximumFractionDigits: 1,
});

const shortFrequency = (hertz: number) =>
  hertz < 1000 ? `${Math.floor(hertz)}` : `${number.format(hertz / 1000)}k`;
const unitFrequency = (hertz: number) =>
  hertz < 1000 ? `${number.format(hertz)} Hz` : `${number.format(hertz / 1000)} kHz`;
const spokenFrequency = (hertz: number) =>
  hertz < 1000 ? `${number.format(hertz)} hertz` : `${number.format(hertz / 1000)} quilohertz`;
/** De 0, em cima, a 1, embaixo. */
const position = (gain: number) => (1 - gain / MAX_BAND_DB) / 2;

interface BandEditorProps {
  /** Em dB, uma por frequência. */
  bands: number[];
  onChange: (index: number, gain: number) => void;
}

/** As faixas como um gráfico: clicar muda uma, e arrastar para o lado desenha a curva. */
export function BandEditor({ bands, onChange }: BandEditorProps) {
  const [active, setActive] = useState<number | null>(null);

  function follow(event: PointerEvent<HTMLDivElement>) {
    const { left, top, width, height } = event.currentTarget.getBoundingClientRect();
    const across = (event.clientX - left) / width;
    const index = clamp(Math.floor(across * COUNT), 0, COUNT - 1);
    setActive(index);
    if (!(event.buttons & 1)) return;
    const gain = (1 - (2 * (event.clientY - top)) / height) * MAX_BAND_DB;
    const next = clamp(Math.round(gain / STEP_DB) * STEP_DB, -MAX_BAND_DB, MAX_BAND_DB);
    if (next !== bands[index]) onChange(index, next);
  }

  function start(event: PointerEvent<HTMLDivElement>) {
    // Sair do gráfico com o botão apertado não solta a faixa.
    event.currentTarget.setPointerCapture?.(event.pointerId);
    follow(event);
  }

  const points = bands.map((gain, index) => `${index + 0.5},${position(gain)}`).join(' ');

  return (
    <div className={styles.root}>
      <div className={styles.gains} aria-hidden="true">
        {GRID_DB.map((gain) => (
          <span key={gain} style={{ '--position': position(gain) } as CSSProperties}>
            {gainFormat.format(gain)}
          </span>
        ))}
      </div>
      <div
        className={styles.plot}
        role="group"
        aria-label="Faixas"
        onPointerDown={start}
        onPointerMove={follow}
        onPointerLeave={() => setActive(null)}
      >
        {GRID_DB.slice(1, -1).map((gain) => (
          <span
            key={gain}
            className={styles.gridLine}
            data-zero={gain === 0 || undefined}
            style={{ '--position': position(gain) } as CSSProperties}
          />
        ))}
        {active === null ? null : (
          <span
            className={styles.readout}
            data-side={active < COUNT / 2 ? 'right' : 'left'}
            aria-hidden="true"
          >
            {unitFrequency(BAND_FREQUENCIES[active] ?? 0)}
            <strong>{gainFormat.format(bands[active] ?? 0)} dB</strong>
          </span>
        )}
        <svg
          className={styles.curve}
          viewBox={`0 0 ${COUNT} 1`}
          preserveAspectRatio="none"
          aria-hidden="true"
        >
          <polygon className={styles.area} points={`0.5,0.5 ${points} ${COUNT - 0.5},0.5`} />
          <polyline className={styles.line} points={points} />
        </svg>
        {BAND_FREQUENCIES.map((frequency, index) => {
          const gain = bands[index] ?? 0;
          return (
            <div
              key={frequency}
              className={styles.band}
              style={{ '--position': position(gain) } as CSSProperties}
            >
              <input
                type="range"
                className={styles.input}
                aria-label={spokenFrequency(frequency)}
                aria-valuetext={`${gainFormat.format(gain)} decibéis`}
                aria-orientation="vertical"
                min={-MAX_BAND_DB}
                max={MAX_BAND_DB}
                step={STEP_DB}
                value={gain}
                onFocus={() => setActive(index)}
                onBlur={() => setActive(null)}
                onChange={(event) => onChange(index, Number(event.target.value))}
              />
              <span className={styles.knob} />
            </div>
          );
        })}
      </div>
      <div className={styles.scale} aria-hidden="true">
        {BAND_FREQUENCIES.map((frequency, index) => (
          <span key={frequency}>{isOctave(index) ? shortFrequency(frequency) : null}</span>
        ))}
      </div>
      <div className={styles.regions} aria-hidden="true">
        {REGIONS.map(({ label, bands: span }) => (
          <span key={label} style={{ flexGrow: span }}>
            {label}
          </span>
        ))}
      </div>
    </div>
  );
}
