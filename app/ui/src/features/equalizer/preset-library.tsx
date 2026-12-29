import { IconButton, SelectField } from '@ishtar-sink/vega';
import { Trash2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import type { EqualizerPreset } from '../../shared/contract';
import styles from './equalizer.module.css';
import { PRESET_FILTERS, presetSections, type PresetFilter } from './presets';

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
  const list = useRef<HTMLDivElement>(null);
  const sections = presetSections(presets, filter);

  // A lista abre no ajuste em uso, que pode estar bem abaixo.
  useEffect(() => {
    const chosen = list.current?.querySelector<HTMLElement>('[aria-pressed="true"]');
    if (list.current && chosen) {
      list.current.scrollTop = chosen.offsetTop - list.current.clientHeight / 2;
    }
  }, []);

  return (
    <section className={`${styles.panel} ${styles.library}`} aria-label="Ajustes prontos">
      <div className={styles.libraryContent}>
        <div className={styles.filter}>
          <SelectField
            label="Categoria"
            options={PRESET_FILTERS}
            value={filter}
            onChange={(value) => {
              setFilter(value as PresetFilter);
              if (list.current) list.current.scrollTop = 0;
            }}
          />
        </div>
        <div ref={list} className={styles.presets}>
          {sections.length === 0 ? <p className={styles.empty}>Nenhum ajuste salvo.</p> : null}
          {sections.map(({ group, label, presets: items }) => (
            <section key={group} aria-label={label}>
              <h3 className={styles.groupTitle}>{label}</h3>
              <ul className={styles.group}>
                {items.map((preset) => (
                  <li key={preset.id} className={styles.presetRow}>
                    <button
                      type="button"
                      className={styles.preset}
                      aria-pressed={preset.id === current}
                      onClick={() => onApply(preset)}
                    >
                      {preset.name}
                    </button>
                    {group === 'custom' ? (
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
            </section>
          ))}
        </div>
      </div>
    </section>
  );
}
