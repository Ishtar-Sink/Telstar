import { Button, Dialog, SelectField, TextField } from '@ishtar-sink/vega';
import { useState, type FormEvent } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import { BAND_FREQUENCIES, type Channel } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { BandSlider } from './band-slider';
import styles from './equalizer.module.css';
import { CUSTOM_LABEL, presetOption, useEqualizerPresets } from './presets';

interface EqualizerDialogProps {
  channel: Channel;
  onClose: () => void;
}

/** Cada mudança vale na hora, para dar para ouvir enquanto ajusta. */
export function EqualizerDialog({ channel, onClose }: EqualizerDialogProps) {
  const { execute } = useMixerActions();
  const presets = useEqualizerPresets();
  const [name, setName] = useState('');
  const { id } = channel;
  const bands = useOptimisticValue(channel.equalizer.bands, (next) =>
    execute({ type: 'setEqualizerBands', channel: id, bands: next }),
  );
  const own = presets.find(
    (preset) => preset.id === channel.equalizer.preset && preset.group === 'custom',
  );

  function changeBand(index: number, gain: number) {
    bands.change(bands.latest().map((current, band) => (band === index ? gain : current)));
  }

  function save(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) return;
    void execute({ type: 'saveEqualizerPreset', channel: id, name });
    setName('');
  }

  return (
    <Dialog
      open
      size="wide"
      title={`Equalizador de ${channel.name}`}
      onClose={onClose}
      actions={
        <Button variant="primary" onClick={onClose}>
          Fechar
        </Button>
      }
    >
      <div className={styles.dialog}>
        <div className={styles.row}>
          <SelectField
            label="Ajuste"
            options={presets.map(presetOption)}
            value={channel.equalizer.preset ?? ''}
            placeholder={CUSTOM_LABEL}
            onChange={(preset) => void execute({ type: 'applyEqualizerPreset', channel: id, preset })}
          />
          {own ? (
            <Button
              variant="danger"
              onClick={() => void execute({ type: 'removeEqualizerPreset', preset: own.id })}
            >
              Excluir ajuste
            </Button>
          ) : null}
        </div>
        <div className={styles.bands} role="group" aria-label="Faixas">
          {BAND_FREQUENCIES.map((frequency, index) => (
            <BandSlider
              key={frequency}
              frequency={frequency}
              gain={bands.value[index] ?? 0}
              onChange={(gain) => changeBand(index, gain)}
            />
          ))}
        </div>
        <form className={styles.row} onSubmit={save}>
          <TextField
            label="Salvar como"
            help="Um ajuste seu com o mesmo nome é substituído."
            value={name}
            maxLength={24}
            autoComplete="off"
            onChange={(event) => setName(event.target.value)}
          />
          <Button type="submit" disabled={!name.trim()}>
            Salvar ajuste
          </Button>
        </form>
      </div>
    </Dialog>
  );
}
