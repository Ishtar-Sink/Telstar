import { MIXES, type Channel, type Level, type Mix } from '../../shared/contract';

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

/** Fora do modo streamer, o canal tem um volume só: o que você ouve ou a voz que você envia. */
export const SINGLE_MIX_HINTS: Record<Mix, string> = {
  monitor: 'O que você ouve',
  stream: 'O que os outros programas recebem do microfone',
};

/** Mesma regra de `ChannelKind::main_mix`, em `crates/core/src/state.rs`. */
export function availableMixes(
  streamerMode: boolean,
  kind: Channel['kind'] = 'application',
): readonly Mix[] {
  if (streamerMode) return MIXES;
  return kind === 'microphone' ? ['stream'] : ['monitor'];
}
