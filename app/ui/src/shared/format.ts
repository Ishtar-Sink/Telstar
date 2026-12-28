export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function percent(fraction: number): string {
  return `${Math.round(fraction * 100)}%`;
}
