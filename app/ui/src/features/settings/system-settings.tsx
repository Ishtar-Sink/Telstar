import { SegmentedField, Switch } from '@ishtar-sink/vega';

import type { Behavior } from '../../shared/contract';
import { percent } from '../../shared/format';
import { PRODUCT_NAME } from '../../shared/product';
import { RangeSetting } from '../../shared/ui/range-setting';
import type { ThemeChoice } from '../theme/theme';
import type { ThemeControl } from '../theme/use-theme';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';
import { useSettingsGroup } from './use-settings-group';

const THEMES: { value: ThemeChoice; label: string }[] = [
  { value: 'system', label: 'Do Windows' },
  { value: 'light', label: 'Claro' },
  { value: 'dark', label: 'Escuro' },
];

export function SystemSettings({ behavior, theme }: { behavior: Behavior; theme: ThemeControl }) {
  const { settings, update } = useSettingsGroup(behavior, (next) => ({
    type: 'setBehavior',
    settings: next,
  }));

  return (
    <div className={styles.section}>
      <SettingsGroup title="Windows">
        <Switch
          label="Abrir junto com o Windows"
          checked={settings.startWithWindows}
          onCheckedChange={(startWithWindows) => update({ startWithWindows })}
        />
        <Switch
          label="Assumir o som do Windows"
          help={`Tudo o que toca passa pelo ${PRODUCT_NAME}. Se ele fechar ou cair, o som volta sozinho para as suas caixas.`}
          checked={settings.manageDefaultDevice}
          onCheckedChange={(manageDefaultDevice) => update({ manageDefaultDevice })}
        />
        {settings.manageDefaultDevice ? (
          <RangeSetting
            label="Volume máximo das caixas se o app cair"
            help="Evita o susto do som voltando no talo."
            min={0}
            max={1}
            step={0.05}
            format={percent}
            value={settings.fallbackVolumeLimit}
            onChange={(fallbackVolumeLimit) => update({ fallbackVolumeLimit })}
          />
        ) : null}
      </SettingsGroup>
      <SettingsGroup title="Aparência">
        <SegmentedField
          label="Tema"
          options={THEMES}
          value={theme.choice}
          onChange={(choice) => theme.choose(choice as ThemeChoice)}
        />
      </SettingsGroup>
    </div>
  );
}
