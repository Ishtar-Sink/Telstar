import { Button, TextField } from '@ishtar-sink/vega';
import { useState, type CSSProperties, type FormEvent } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { Screen } from '../../shared/ui/screen';
import { BandEditor } from './band-editor';
import styles from './equalizer.module.css';
import { PresetLibrary } from './preset-library';
import { CUSTOM_LABEL, initialFilter, useEqualizerPresets } from './presets';

const FLAT = 'flat';

interface EqualizerScreenProps {
  channel: Channel;
  channels: Channel[];
  onChannelChange: (id: string) => void;
  onBack: () => void;
}

export function EqualizerScreen({
  channel,
  channels,
  onChannelChange,
  onBack,
}: EqualizerScreenProps) {
  const channelSwitch = (
    <div className={styles.channels} role="group" aria-label="Canal">
      {channels.map(({ id, name, color }) => (
        <button
          key={id}
          type="button"
          className={styles.chip}
          style={{ '--channel-color': color } as CSSProperties}
          aria-pressed={id === channel.id}
          onClick={() => onChannelChange(id)}
        >
          {name}
        </button>
      ))}
    </div>
  );

  return (
    <Screen title="Equalizador" aside={channelSwitch} onBack={onBack}>
      {/* A chave limpa o nome digitado e o filtro ao trocar de canal. */}
      <ChannelEqualizer key={channel.id} channel={channel} />
    </Screen>
  );
}

/** Cada mudança vale na hora, para dar para ouvir enquanto ajusta. */
function ChannelEqualizer({ channel }: { channel: Channel }) {
  const { execute } = useMixerActions();
  const presets = useEqualizerPresets();
  const { id, equalizer } = channel;
  const current = presets.find((preset) => preset.id === equalizer.preset);
  // Um ajuste do usuário aberto para edição já traz o nome dele: salvar o atualiza.
  const [name, setName] = useState(current?.group === 'custom' ? current.name : '');
  const bands = useOptimisticValue(equalizer.bands, (next) =>
    execute({ type: 'setEqualizerBands', channel: id, bands: next }),
  );
  const apply = (preset: string) =>
    void execute({ type: 'applyEqualizerPreset', channel: id, preset });

  function changeBand(index: number, gain: number) {
    bands.change(bands.latest().map((other, band) => (band === index ? gain : other)));
  }

  function save(event: FormEvent) {
    event.preventDefault();
    if (name.trim()) void execute({ type: 'saveEqualizerPreset', channel: id, name });
  }

  return (
    <div
      className={styles.columns}
      style={{ '--channel-color': channel.color } as CSSProperties}
    >
      <PresetLibrary
        presets={presets}
        current={equalizer.preset}
        initialFilter={initialFilter(channel.kind)}
        onApply={(preset) => {
          setName(preset.group === 'custom' ? preset.name : '');
          apply(preset.id);
        }}
        onRemove={(preset) => void execute({ type: 'removeEqualizerPreset', preset: preset.id })}
      />
      <section className={styles.editor} aria-label="Ajuste atual">
        <div className={styles.editorHeader}>
          <h2 className={styles.current}>{current?.name ?? CUSTOM_LABEL}</h2>
          <Button
            className={styles.reset}
            variant="ghost"
            disabled={equalizer.preset === FLAT}
            onClick={() => apply(FLAT)}
          >
            Zerar
          </Button>
        </div>
        <BandEditor bands={bands.value} onChange={changeBand} />
        <form className={styles.save} onSubmit={save}>
          <TextField
            label="Salvar como"
            help="Usar o nome de um ajuste seu o substitui."
            value={name}
            maxLength={24}
            autoComplete="off"
            onChange={(event) => setName(event.target.value)}
          />
          <Button type="submit" disabled={!name.trim()}>
            Salvar ajuste
          </Button>
        </form>
      </section>
    </div>
  );
}
