import type { AudioDevice, MixerState } from '../../shared/contract';

/** O 5.1 é o menor formato com som atrás do ouvinte. */
const MIN_SURROUND_CHANNELS = 6;

/** O que impede o surround de ser ouvido agora. */
export type SurroundBlocker =
  | { reason: 'cable'; device: string }
  | { reason: 'speakers'; device: string };

/** A escolha do usuário vale mais que a informação do Windows. */
export function usesHeadphones(state: MixerState, device: AudioDevice): boolean {
  return state.headphones[device.id] ?? device.headphones;
}

/** O cabo vem antes: sem ele em 7.1, trocar de saída não resolve. */
export function findSurroundBlocker(
  state: MixerState,
  devices: AudioDevice[],
): SurroundBlocker | null {
  const chosen = (id: string | null) => devices.find((device) => device.id === id);
  const sink = chosen(state.devices.sink);
  // Zero é formato desconhecido.
  if (sink && sink.channels > 0 && sink.channels < MIN_SURROUND_CHANNELS) {
    return { reason: 'cable', device: shortName(sink) };
  }
  const monitor = chosen(state.devices.monitor);
  if (monitor && !usesHeadphones(state, monitor)) {
    return { reason: 'speakers', device: monitor.name };
  }
  return null;
}

/** “CABLE Input (VB-Audio Virtual Cable)” aparece no painel do Windows como “CABLE Input”. */
function shortName({ name }: AudioDevice): string {
  return name.replace(/ \(.*\)$/, '');
}
