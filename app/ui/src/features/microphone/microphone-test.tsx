import { Button, Callout, ProgressBar, SegmentedField } from '@ishtar-sink/vega';
import { Mic, Play, Square } from 'lucide-react';

import type { MicrophoneTestAction, MicrophoneTestStatus } from '../../shared/contract';
import { percent } from '../../shared/format';
import styles from './microphone.module.css';

const VERSIONS = [
  { value: 'treated', label: 'Tratado' },
  { value: 'original', label: 'Original' },
];

interface MicrophoneTestProps {
  status: MicrophoneTestStatus | null;
  error: string | null;
  control: (action: MicrophoneTestAction) => void;
}

/** Grava um trecho e o repete, para comparar o antes e o depois enquanto se mexe nos ajustes. */
export function MicrophoneTest({ status, error, control }: MicrophoneTestProps) {
  const phase = status?.phase ?? 'idle';
  const progress = status?.progress ?? 0;

  return (
    <section className={styles.test} aria-label="Teste do microfone">
      <h2 className={styles.testTitle}>Testar</h2>
      <p className={styles.testHelp}>
        Grave 8 segundos falando e fazendo o barulho que incomoda, como digitar. Depois, mexa nos
        ajustes enquanto ouve. Só você escuta a gravação.
      </p>
      {phase === 'idle' ? null : (
        <ProgressBar
          size="compact"
          label={phase === 'recording' ? 'Gravando' : 'Tocando em repetição'}
          value={progress}
          max={1}
          valueText={percent(progress)}
        />
      )}
      {phase === 'playing' ? (
        <SegmentedField
          label="O que você ouve"
          options={VERSIONS}
          value={status?.treated ? 'treated' : 'original'}
          onChange={(version) => control({ type: 'play', treated: version === 'treated' })}
        />
      ) : null}
      <div className={styles.testActions}>
        {phase === 'recording' ? (
          <Button variant="primary" onClick={() => control({ type: 'play', treated: true })}>
            <Play size={16} aria-hidden="true" /> Parar e ouvir
          </Button>
        ) : (
          <Button
            variant={status?.hasRecording ? undefined : 'primary'}
            onClick={() => control({ type: 'record' })}
          >
            <Mic size={16} aria-hidden="true" />{' '}
            {status?.hasRecording ? 'Gravar de novo' : 'Gravar'}
          </Button>
        )}
        {phase === 'idle' && status?.hasRecording ? (
          <Button variant="primary" onClick={() => control({ type: 'play', treated: true })}>
            <Play size={16} aria-hidden="true" /> Ouvir
          </Button>
        ) : null}
        {phase === 'playing' ? (
          <Button onClick={() => control({ type: 'stop' })}>
            <Square size={16} aria-hidden="true" /> Parar
          </Button>
        ) : null}
      </div>
      {error ? (
        <Callout tone="danger" live="polite">
          {error}
        </Callout>
      ) : null}
    </section>
  );
}
