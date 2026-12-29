import { Badge, IconButton } from '@ishtar-sink/vega';
import { Trash2 } from 'lucide-react';
import { useState } from 'react';

import type { EqualizerPreset } from '../../shared/contract';
import styles from './equalizer.module.css';
import { filterPresets, GROUP_LABELS, PRESET_FILTERS, type PresetFilter } from './presets';

interface PresetLibraryProps {
  presets: EqualizerPreset[];
  current: string | null;
  initialFilter: PresetFilter;
  onApply: (preset: EqualizerPreset) => void;
  onRemove: (preset: EqualizerPreset) => void;
}

export function PresetLibrary({
  presets,
  current,
  initialFilter,
  onApply,
  onRemove,
}: PresetLibraryProps) {
  const [filter, setFilter] = useState(initialFilter);
  const shown = filterPresets(presets, filter);

  return (
    <section className={styles.library} aria-label="Ajustes prontos">
      <div className={styles.libraryContent}>
        <div className={styles.filters} role="group" aria-label="Categoria">
          {PRESET_FILTERS.map(({ value, label }) => (
            <button
              key={value}
              type="button"
              className={styles.chip}
              aria-pressed={value === filter}
              onClick={() => setFilter(value)}
            >
              {label}
            </button>
          ))}
        </div>
        {shown.length === 0 ? (
          <p className={styles.empty}>Mexa nas faixas e salve: seu ajuste aparece aqui.</p>
        ) : (
          <ul className={styles.presets}>
            {shown.map((preset) => (
              <li key={preset.id} className={styles.presetRow}>
                <button
                  type="button"
                  className={styles.preset}
                  aria-pressed={preset.id === current}
                  onClick={() => onApply(preset)}
                >
                  <span className={styles.presetName}>{preset.name}</span>
                  <Badge tone="neutral">{GROUP_LABELS[preset.group]}</Badge>
                </button>
                {preset.group === 'custom' ? (
                  <IconButton
                    aria-label={`Excluir ${preset.name}`}
                    title="Excluir"
                    icon={<Trash2 size={16} />}
                    onClick={() => onRemove(preset)}
                  />
                ) : null}
              </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  );
}
