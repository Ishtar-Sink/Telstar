import { SelectField, Switch } from '@ishtar-sink/vega';

import type { OverlayPosition, OverlaySettings as Settings } from '../../shared/contract';
import { percent } from '../../shared/format';
import { ColorSetting } from '../../shared/ui/color-setting';
import { RangeSetting } from '../../shared/ui/range-setting';
import { SettingsGroup } from './settings-group';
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
      <SettingsGroup title="Volume">
        <Switch
          label="Mostrar o volume na tela"
          help="Aparece quando você mexe no volume pelo controlador."
          checked={settings.volumeEnabled}
          onCheckedChange={(volumeEnabled) => update({ volumeEnabled })}
        />
        {settings.volumeEnabled ? (
          <>
            <Switch
              label="Usar a cor de cada canal"
              help="Desligue para escolher uma cor só."
              checked={settings.volumeColor === null}
              onCheckedChange={(perChannel) =>
                update({ volumeColor: perChannel ? null : DEFAULT_VOLUME_COLOR })
              }
            />
            <div className={settings.volumeColor === null ? undefined : styles.pair}>
              <SelectField
                label="Lugar do volume"
                options={POSITIONS}
                value={settings.volumePosition}
                onChange={(value) => update({ volumePosition: value as OverlayPosition })}
              />
              {settings.volumeColor === null ? null : (
                <ColorSetting
                  label="Cor do volume"
                  value={settings.volumeColor}
                  onChange={(volumeColor) => update({ volumeColor })}
                />
              )}
            </div>
          </>
        ) : null}
      </SettingsGroup>
      <SettingsGroup title="Microfone mudo">
        <Switch
          label="Mostrar um ícone na tela"
          help="Fica na tela enquanto o microfone estiver mudo."
          checked={settings.microphoneEnabled}
          onCheckedChange={(microphoneEnabled) => update({ microphoneEnabled })}
        />
        {settings.microphoneEnabled ? (
          <div className={styles.pair}>
            <SelectField
              label="Lugar do ícone"
              options={POSITIONS}
              value={settings.microphonePosition}
              onChange={(value) => update({ microphonePosition: value as OverlayPosition })}
            />
            <ColorSetting
              label="Cor do ícone"
              value={settings.microphoneColor}
              onChange={(microphoneColor) => update({ microphoneColor })}
            />
          </div>
        ) : null}
        <Switch
          label="Tocar um som ao silenciar"
          help="Só você ouve; ele não vai para a live."
          checked={settings.cueEnabled}
          onCheckedChange={(cueEnabled) => update({ cueEnabled })}
        />
        {settings.cueEnabled ? (
          <RangeSetting
            label="Volume desse som"
            min={0}
            max={1}
            step={0.05}
            format={percent}
            value={settings.cueVolume}
            onChange={(cueVolume) => update({ cueVolume })}
          />
        ) : null}
      </SettingsGroup>
    </div>
  );
}
