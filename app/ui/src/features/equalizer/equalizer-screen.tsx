import { Button } from '@ishtar-sink/vega';
import { RotateCcw, Save } from 'lucide-react';
import { useState, type CSSProperties } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { Screen } from '../../shared/ui/screen';
import { LevelingSetting } from '../leveling/leveling-setting';
import type { SurroundBlocker } from '../surround/surround-output';
import { IS_LINUX } from '../../shared/platform';
import { SurroundSetting } from '../surround/surround-setting';
import { BandEditor } from './band-editor';
import styles from './equalizer.module.css';
import { PresetLibrary } from './preset-library';
import { CUSTOM_LABEL, initialFilter, useEqualizerPresets } from './presets';
import { SavePresetDialog } from './save-preset-dialog';

const FLAT = 'flat';

interface EqualizerScreenProps {
  channel: Channel;
  channels: Channel[];
  surroundBlocker: SurroundBlocker | null;
  onChannelChange: (id: string) => void;
  onBack: () => void;
}

export function EqualizerScreen({
  channel,
  channels,
  surroundBlocker,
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
      {/* A chave limpa o nome sugerido e o filtro ao trocar de canal. */}
      <ChannelEqualizer key={channel.id} channel={channel} surroundBlocker={surroundBlocker} />
    </Screen>
  );
}

/** Cada mudança vale na hora, para dar para ouvir enquanto ajusta. */
function ChannelEqualizer({
  channel,
  surroundBlocker,
}: Pick<EqualizerScreenProps, 'channel' | 'surroundBlocker'>) {
  const { execute } = useMixerActions();
  const presets = useEqualizerPresets();
  const { id, equalizer } = channel;
  const current = presets.find((preset) => preset.id === equalizer.preset);
  // Mexer numa faixa solta a curva do ajuste; o nome dele continua como sugestão ao salvar.
  const [savedName, setSavedName] = useState(current?.group === 'custom' ? current.name : '');
  const [isSaving, setSaving] = useState(false);
  const bands = useOptimisticValue(equalizer.bands, (next) =>
    execute({ type: 'setEqualizerBands', channel: id, bands: next }),
  );
  const apply = (preset: string) =>
    void execute({ type: 'applyEqualizerPreset', channel: id, preset });

  function changeBand(index: number, gain: number) {
    bands.change(bands.latest().map((other, band) => (band === index ? gain : other)));
  }

  function save(name: string) {
    setSavedName(name);
    void execute({ type: 'saveEqualizerPreset', channel: id, name });
  }

  return (
    <div className={styles.columns} style={{ '--channel-color': channel.color } as CSSProperties}>
      <PresetLibrary
        presets={presets}
        current={equalizer.preset}
        initialFilter={initialFilter(channel.kind)}
        onApply={(preset) => {
          setSavedName(preset.group === 'custom' ? preset.name : '');
          apply(preset.id);
        }}
        onRemove={(preset) => void execute({ type: 'removeEqualizerPreset', preset: preset.id })}
      />
      <div className={styles.editor}>
        <section className={`${styles.panel} ${styles.curve}`} aria-label="Curva">
          <div className={styles.curveHeader}>
            <h2 className={styles.current}>{current?.name ?? CUSTOM_LABEL}</h2>
            <Button
              variant="ghost"
              icon={<RotateCcw size={16} />}
              disabled={equalizer.preset === FLAT}
              onClick={() => apply(FLAT)}
            >
              Zerar
            </Button>
            <Button icon={<Save size={16} />} onClick={() => setSaving(true)}>
              Salvar…
            </Button>
          </div>
          <BandEditor bands={bands.value} onChange={changeBand} />
        </section>
        <section className={styles.panel} aria-label="Nivelamento">
          <LevelingSetting channel={channel} />
        </section>
        {channel.kind === 'application' && !IS_LINUX ? (
          <section className={styles.panel} aria-label="Surround">
            <SurroundSetting channel={channel} blocker={surroundBlocker} />
          </section>
        ) : null}
      </div>
      {isSaving ? (
        <SavePresetDialog
          initialName={savedName}
          savedNames={presets.filter(({ group }) => group === 'custom').map(({ name }) => name)}
          onConfirm={save}
          onClose={() => setSaving(false)}
        />
      ) : null}
    </div>
  );
}
