import type { Channel } from '../../shared/contract';

const SUGGESTIONS = ['#ef4444', '#eab308', '#14b8a6', '#6366f1', '#f97316', '#84cc16', '#d946ef'];

/** Primeira cor sugerida que nenhum canal usa. */
export function suggestColor(channels: Channel[]): string {
  const used = new Set(channels.map((channel) => channel.color.toLowerCase()));
  return SUGGESTIONS.find((color) => !used.has(color)) ?? SUGGESTIONS[0]!;
}
