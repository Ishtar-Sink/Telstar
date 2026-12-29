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
          label="Iniciar com o Windows"
          checked={settings.startWithWindows}
          onCheckedChange={(startWithWindows) => update({ startWithWindows })}
        />
        <Switch
          label={`Usar o ${PRODUCT_NAME} como saída padrão`}
          help={`Direciona o áudio do Windows para o mixer. Se o app for encerrado ou falhar, a saída física é restaurada.`}
          checked={settings.manageDefaultDevice}
          onCheckedChange={(manageDefaultDevice) => update({ manageDefaultDevice })}
        />
        {settings.manageDefaultDevice ? (
          <RangeSetting
            label="Limite de volume ao restaurar a saída"
            help="Volume máximo aplicado à saída física quando o áudio volta para ela."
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
