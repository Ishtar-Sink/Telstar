import { SelectField, Switch } from '@ishtar-sink/vega';

import type { OverlayPosition, OverlaySettings as Settings } from '../../shared/contract';
import { percent } from '../../shared/format';
import { ColorSetting } from '../../shared/ui/color-setting';
import { RangeSetting } from '../../shared/ui/range-setting';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';
import { useSettingsGroup } from './use-settings-group';

const POSITIONS: { value: OverlayPosition; label: string }[] = [
  { value: 'top-left', label: 'Superior esquerda' },
  { value: 'top-center', label: 'Superior central' },
  { value: 'top-right', label: 'Superior direita' },
  { value: 'bottom-left', label: 'Inferior esquerda' },
  { value: 'bottom-center', label: 'Inferior central' },
  { value: 'bottom-right', label: 'Inferior direita' },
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
          help="Aparece ao alterar o volume pelo controlador."
          checked={settings.volumeEnabled}
          onCheckedChange={(volumeEnabled) => update({ volumeEnabled })}
        />
        {settings.volumeEnabled ? (
          <>
            <Switch
              label="Usar a cor de cada canal"
              help="Desativado, uma única cor vale para todos os canais."
              checked={settings.volumeColor === null}
              onCheckedChange={(perChannel) =>
                update({ volumeColor: perChannel ? null : DEFAULT_VOLUME_COLOR })
              }
            />
            <div className={settings.volumeColor === null ? undefined : styles.pair}>
              <SelectField
                label="Posição do volume"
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
          label="Mostrar ícone na tela"
          help="Permanece visível enquanto o microfone estiver mudo."
          checked={settings.microphoneEnabled}
          onCheckedChange={(microphoneEnabled) => update({ microphoneEnabled })}
        />
        {settings.microphoneEnabled ? (
          <div className={styles.pair}>
            <SelectField
              label="Posição do ícone"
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
          help="Toca apenas na sua saída, fora da mixagem Live."
          checked={settings.cueEnabled}
          onCheckedChange={(cueEnabled) => update({ cueEnabled })}
        />
        {settings.cueEnabled ? (
          <RangeSetting
            label="Volume do som"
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
