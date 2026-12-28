import { Switch } from '@ishtar-sink/vega';

import type { MicrophoneProcessing } from '../../shared/contract';
import { RangeSetting } from '../../shared/ui/range-setting';
import styles from './settings.module.css';
import { useMicrophoneProcessing } from './use-microphone-processing';

export function MicrophoneSettings({ microphone }: { microphone: MicrophoneProcessing }) {
  const { settings, update } = useMicrophoneProcessing(microphone);

  return (
    <div className={styles.section}>
      <Switch
        label="Redução de ruído"
        help="Tira teclado, ventilador e chiado da sua voz."
        checked={settings.noiseSuppression}
        onCheckedChange={(noiseSuppression) => update({ noiseSuppression })}
      />
      <Switch
        label="Silenciar entre falas (gate)"
        help="Fecha o microfone quando você não está falando."
        checked={settings.gateEnabled}
        onCheckedChange={(gateEnabled) => update({ gateEnabled })}
      />
      <RangeSetting
        label="Abrir o microfone a partir de"
        help="Mais perto de zero exige falar mais alto. Se cortar o fim das frases, diminua."
        min={-70}
        max={-10}
        step={1}
        format={(value) => `${Math.round(value)} dB`}
        value={settings.gateThresholdDb}
        disabled={!settings.gateEnabled}
        onChange={(gateThresholdDb) => update({ gateThresholdDb })}
      />
    </div>
  );
}
