import { SegmentedField, Switch } from '@ishtar-sink/vega';

import type { MicrophoneProcessing, SuppressionModel } from '../../shared/contract';
import { percent } from '../../shared/format';
import { RangeSetting } from '../../shared/ui/range-setting';
import { SettingsGroup } from '../settings/settings-group';
import settingsStyles from '../settings/settings.module.css';
import { MicrophoneTest } from './microphone-test';
import { useMicrophoneProcessing } from './use-microphone-processing';
import { useMicrophoneTest } from './use-microphone-test';
import { LEVEL_RANGE_DB, VoiceLevel } from './voice-level';

const MIN_STRENGTH = 0.1;

const MODELS = [
  { value: 'light', label: 'Leve' },
  { value: 'advanced', label: 'Avançada' },
];
const MODEL_HELP: Record<SuppressionModel, string> = {
  light: 'Gasta pouco e quase não atrasa a voz.',
  advanced: 'Tira muito mais ruído. Usa mais processador e atrasa a voz em 0,05 s.',
};

/** Os ajustes da voz e, embaixo, o teste deles. */
export function MicrophoneSettings({ microphone }: { microphone: MicrophoneProcessing }) {
  const { settings, update } = useMicrophoneProcessing(microphone);
  const test = useMicrophoneTest();

  return (
    <div className={settingsStyles.section}>
      <SettingsGroup title="Redução de ruído">
        <Switch
          label="Tirar o ruído da sua voz"
          help="Teclado, ventilador e chiado."
          checked={settings.noiseSuppression}
          onCheckedChange={(noiseSuppression) => update({ noiseSuppression })}
        />
        {settings.noiseSuppression ? (
          <>
            <SegmentedField
              label="Tipo"
              help={MODEL_HELP[settings.suppressionModel]}
              options={MODELS}
              value={settings.suppressionModel}
              onChange={(model) => update({ suppressionModel: model as SuppressionModel })}
            />
            <RangeSetting
              label="Força"
              help="Se a voz soar abafada ou cortada, diminua."
              min={MIN_STRENGTH}
              max={1}
              step={0.05}
              format={percent}
              value={settings.suppressionStrength}
              onChange={(suppressionStrength) => update({ suppressionStrength })}
            />
          </>
        ) : null}
      </SettingsGroup>
      <SettingsGroup title="Silêncio entre falas">
        <Switch
          label="Silenciar entre falas"
          help="Fecha o microfone quando você não está falando."
          checked={settings.gateEnabled}
          onCheckedChange={(gateEnabled) => update({ gateEnabled })}
        />
        {settings.gateEnabled ? (
          <>
            <RangeSetting
              label="Abrir o microfone a partir de"
              help="Deixe a marca acima do ruído e abaixo da sua voz."
              min={LEVEL_RANGE_DB.min}
              max={LEVEL_RANGE_DB.max}
              step={1}
              format={(value) => `${Math.round(value)} dB`}
              value={settings.gateThresholdDb}
              onChange={(gateThresholdDb) => update({ gateThresholdDb })}
            />
            <VoiceLevel
              level={test.status?.voiceLevel ?? 0}
              isOpen={test.status?.isOpen ?? false}
              thresholdDb={settings.gateThresholdDb}
            />
          </>
        ) : null}
      </SettingsGroup>
      <MicrophoneTest {...test} />
    </div>
  );
}
