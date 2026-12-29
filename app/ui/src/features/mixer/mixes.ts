import type { Level, Mix } from '../../shared/contract';

interface MixTexts {
  title: string;
  /** Completa "Chat …" no nome acessível dos controles. */
  suffix: string;
  hint: string;
}

/** O geral corta esta mixagem inteira, seja qual for o volume dos canais. */
export const isSilent = ({ muted, volume }: Level) => muted || volume === 0;

export const MIX_TEXTS: Record<Mix, MixTexts> = {
  monitor: { title: 'Você', suffix: 'para você', hint: 'Mixagem da sua saída' },
  stream: { title: 'Live', suffix: 'na live', hint: 'Mixagem da transmissão' },
};
