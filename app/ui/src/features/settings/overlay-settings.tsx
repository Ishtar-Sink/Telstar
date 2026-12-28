import { SelectField, Switch } from '@ishtar-sink/vega';

import type { OverlayPosition, OverlaySettings as Settings } from '../../shared/contract';
import { percent } from '../../shared/format';
import { ColorSetting } from '../../shared/ui/color-setting';
import { RangeSetting } from '../../shared/ui/range-setting';
import styles from './settings.module.css';
import { useSettingsGroup } from './use-settings-group';

const POSITIONS: { value: OverlayPosition; label: string }[] = [
  { value: 'top-left', label: 'Em cima, à esquerda' },
  { value: 'top-center', label: 'Em cima, no meio' },
  { value: 'top-right', label: 'Em cima, à direita' },
  { value: 'bottom-left', label: 'Embaixo, à esquerda' },
  { value: 'bottom-center', label: 'Embaixo, no meio' },
  { value: 'bottom-right', label: 'Embaixo, à direita' },
];

const DEFAULT_VOLUME_COLOR = '#e74856';

export function OverlaySettings({ overlay }: { overlay: Settings }) {
  const { settings, update } = useSettingsGroup(overlay, (next) => ({
    type: 'setOverlay',
    settings: next,
  }));

  return (
    <div className={styles.section}>
      <Switch
        label="Mostrar o volume na tela"
        help="Aparece quando você mexe no volume pelo controlador."
        checked={settings.volumeEnabled}
        onCheckedChange={(volumeEnabled) => update({ volumeEnabled })}
      />
      <Switch
        label="Usar a cor de cada canal na barra"
        help="Desligue para escolher uma cor só."
        checked={settings.volumeColor === null}
        disabled={!settings.volumeEnabled}
        onCheckedChange={(perChannel) =>
          update({ volumeColor: perChannel ? null : DEFAULT_VOLUME_COLOR })
        }
      />
      <div className={settings.volumeColor === null ? undefined : styles.pair}>
        <SelectField
          label="Lugar do volume"
          options={POSITIONS}
          value={settings.volumePosition}
          disabled={!settings.volumeEnabled}
          onChange={(value) => update({ volumePosition: value as OverlayPosition })}
        />
        {settings.volumeColor !== null && (
          <ColorSetting
            label="Cor do volume"
            value={settings.volumeColor}
            disabled={!settings.volumeEnabled}
            onChange={(volumeColor) => update({ volumeColor })}
          />
        )}
      </div>
      <Switch
        label="Avisar que o microfone está mudo"
        help="Um ícone fica na tela enquanto o microfone estiver mudo."
        checked={settings.microphoneEnabled}
        onCheckedChange={(microphoneEnabled) => update({ microphoneEnabled })}
      />
      <div className={styles.pair}>
        <SelectField
          label="Lugar do aviso"
          options={POSITIONS}
          value={settings.microphonePosition}
          disabled={!settings.microphoneEnabled}
          onChange={(value) => update({ microphonePosition: value as OverlayPosition })}
        />
        <ColorSetting
          label="Cor do aviso"
          value={settings.microphoneColor}
          disabled={!settings.microphoneEnabled}
          onChange={(microphoneColor) => update({ microphoneColor })}
        />
      </div>
      <Switch
        label="Som ao silenciar o microfone"
        help="Só você ouve; ele não vai para a live."
        checked={settings.cueEnabled}
        onCheckedChange={(cueEnabled) => update({ cueEnabled })}
      />
      <RangeSetting
        label="Volume desse som"
        min={0}
        max={1}
        step={0.05}
        format={percent}
        value={settings.cueVolume}
        disabled={!settings.cueEnabled}
        onChange={(cueVolume) => update({ cueVolume })}
      />
    </div>
  );
}
