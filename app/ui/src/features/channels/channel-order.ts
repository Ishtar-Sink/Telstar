import type { Channel } from '../../shared/contract';

export function applicationChannels(channels: Channel[]): Channel[] {
  return channels.filter((channel) => channel.kind === 'application');
}

export function microphoneChannels(channels: Channel[]): Channel[] {
  return channels.filter((channel) => channel.kind === 'microphone');
}

/**
 * Índice para `moveChannel` pôr o canal no lugar do vizinho, ou `null` na ponta. O índice conta
 * todos os canais, mas o vizinho é o que aparece ao lado: o microfone fica fora da fila.
 */
export function neighborIndex(channels: Channel[], id: string, direction: -1 | 1): number | null {
  const visible = applicationChannels(channels);
  const position = visible.findIndex((channel) => channel.id === id);
  const neighbor = position < 0 ? undefined : visible[position + direction];
  return neighbor ? channels.indexOf(neighbor) : null;
}
