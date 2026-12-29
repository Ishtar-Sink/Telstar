import type { MicrophoneTestAction, MicrophoneTestStatus } from '../shared/contract';

const RECORDING_MS = 8000;

/** Imita o teste do motor: grava, toca em repetição e guarda a gravação. */
export function createDemoMicrophoneTest(now = () => performance.now()) {
  let phase: MicrophoneTestStatus['phase'] = 'idle';
  let treated = true;
  let startedAt = 0;
  let length = 0;

  const enter = (next: typeof phase, at: number) => {
    phase = next;
    startedAt = at;
  };
  const advance = () => {
    if (phase === 'recording') {
      length = Math.min(RECORDING_MS, now() - startedAt);
      if (length === RECORDING_MS) enter('playing', startedAt + RECORDING_MS);
    }
  };

  return {
    status(): MicrophoneTestStatus {
      advance();
      const elapsed = now() - startedAt;
      const progress = { idle: 0, recording: elapsed / RECORDING_MS, playing: (elapsed / length) % 1 };
      const voiceLevel = 0.04 + 0.12 * Math.abs(Math.sin(now() / 260));
      return {
        phase,
        treated,
        hasRecording: length > 0 && phase !== 'recording',
        progress: progress[phase],
        voiceLevel,
        isOpen: voiceLevel > 0.06,
      };
    },
    control(action: MicrophoneTestAction) {
      advance();
      if (action.type === 'record') {
        treated = true;
        length = 0;
        enter('recording', now());
      } else if (action.type === 'stop') {
        enter('idle', now());
      } else {
        treated = action.treated;
        if (phase !== 'playing' && length > 0) enter('playing', now());
      }
    },
  };
}
