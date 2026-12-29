import { Switch } from '@ishtar-sink/vega';

import type { MicrophoneProcessing } from '../../shared/contract';
import { percent } from '../../shared/format';
import { RangeSetting } from '../../shared/ui/range-setting';
import { MicrophoneTest } from './microphone-test';
import styles from './microphone.module.css';
import { useMicrophoneProcessing } from './use-microphone-processing';
import { useMicrophoneTest } from './use-microphone-test';
import { LEVEL_RANGE_DB, VoiceLevel } from './voice-level';

const MIN_STRENGTH = 0.1;

/** Os ajustes da voz e, ao lado, o teste deles. */
export function MicrophoneSettings({ microphone }: { microphone: MicrophoneProcessing }) {
  const { settings, update } = useMicrophoneProcessing(microphone);
  const test = useMicrophoneTest();

  return (
    <div className={styles.columns}>
      <div className={styles.column}>
        <Switch
          label="Redução de ruído"
          help="Tira teclado, ventilador e chiado da sua voz."
          checked={settings.noiseSuppression}
          onCheckedChange={(noiseSuppression) => update({ noiseSuppression })}
        />
        <RangeSetting
          label="Força"
          help="Se a voz soar abafada ou cortada, diminua."
          min={MIN_STRENGTH}
          max={1}
          step={0.05}
          format={percent}
          value={settings.suppressionStrength}
          disabled={!settings.noiseSuppression}
          onChange={(suppressionStrength) => update({ suppressionStrength })}
        />
        <Switch
          label="Silenciar entre falas"
          help="Fecha o microfone quando você não está falando."
          checked={settings.gateEnabled}
          onCheckedChange={(gateEnabled) => update({ gateEnabled })}
        />
        <RangeSetting
          label="Abrir o microfone a partir de"
          help="Deixe acima do ruído e abaixo da sua voz. Se cortar o fim das frases, diminua."
          min={LEVEL_RANGE_DB.min}
          max={LEVEL_RANGE_DB.max}
          step={1}
          format={(value) => `${Math.round(value)} dB`}
          value={settings.gateThresholdDb}
          disabled={!settings.gateEnabled}
          onChange={(gateThresholdDb) => update({ gateThresholdDb })}
        />
      </div>
      <div className={styles.column}>
        <VoiceLevel
          level={test.status?.voiceLevel ?? 0}
          isOpen={test.status?.isOpen ?? false}
          thresholdDb={settings.gateEnabled ? settings.gateThresholdDb : undefined}
        />
        <MicrophoneTest {...test} />
      </div>
    </div>
  );
}
