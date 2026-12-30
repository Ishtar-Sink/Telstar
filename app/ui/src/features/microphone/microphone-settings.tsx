import { SegmentedField, Switch } from '@ishtar-sink/vega';

import type { MicrophoneProcessing, OptionalFilter, SuppressionModel } from '../../shared/contract';
import { percent } from '../../shared/format';
import { IS_LINUX } from '../../shared/platform';
import { RangeSetting } from '../../shared/ui/range-setting';
import { SettingsGroup } from '../settings/settings-group';
import settingsStyles from '../settings/settings.module.css';
import { MicrophoneTest } from './microphone-test';
import { NvidiaNotice } from './nvidia-notice';
import { useMicrophoneProcessing } from './use-microphone-processing';
import { useMicrophoneTest } from './use-microphone-test';
import { LEVEL_RANGE_DB, VoiceLevel } from './voice-level';

const MIN_STRENGTH = 0.1;

const MODELS = [
  { value: 'light', label: 'Leve' },
  { value: 'advanced', label: 'Avançada' },
  ...(IS_LINUX ? [] : [{ value: 'nvidia', label: 'NVIDIA' }]),
];
const MODEL_HELP: Record<SuppressionModel, string> = {
  light: 'Baixo uso de processador. Atraso de 10 ms na voz.',
  advanced: 'Remove mais ruído, com maior uso de processador. Atraso de 50 ms na voz.',
  nvidia:
    'Usa a placa de vídeo RTX. Remove mais que a Leve e menos que a Avançada. Atraso de 70 ms na voz.',
};

interface MicrophoneSettingsProps {
  microphone: MicrophoneProcessing;
  nvidiaFilter: OptionalFilter;
}

/** Os ajustes da voz e, embaixo, o teste deles. */
export function MicrophoneSettings({ microphone, nvidiaFilter }: MicrophoneSettingsProps) {
  const { settings, update } = useMicrophoneProcessing(microphone);
  const test = useMicrophoneTest();

  return (
    <div className={settingsStyles.section}>
      <SettingsGroup title="Redução de ruído">
        <Switch
          label="Reduzir ruído"
          help="Atenua sons de fundo, como teclado, ventilador e chiado."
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
            {settings.suppressionModel === 'nvidia' ? <NvidiaNotice filter={nvidiaFilter} /> : null}
            <RangeSetting
              label="Intensidade"
              help="Valores altos removem mais ruído, mas podem abafar ou cortar a voz."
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
          help="Fecha o microfone quando o nível da voz fica abaixo do limiar (noise gate)."
          checked={settings.gateEnabled}
          onCheckedChange={(gateEnabled) => update({ gateEnabled })}
        />
        {settings.gateEnabled ? (
          <>
            <RangeSetting
              label="Limiar de abertura"
              help="Ajuste para um nível acima do ruído de fundo e abaixo da voz."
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
