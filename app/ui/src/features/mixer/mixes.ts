import type { Mix } from '../../shared/contract';

interface MixTexts {
  title: string;
  /** Completa "Chat …" no nome acessível dos controles. */
  suffix: string;
  hint: string;
}

export const MIX_TEXTS: Record<Mix, MixTexts> = {
  monitor: { title: 'Você', suffix: 'para você', hint: 'Mixagem da sua saída' },
  stream: { title: 'Live', suffix: 'na live', hint: 'Mixagem da transmissão' },
};
