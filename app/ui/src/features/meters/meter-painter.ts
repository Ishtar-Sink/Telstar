import type { LevelPeak, Meters, Mix } from '../../shared/contract';
import { MASTER, MIXES } from '../../shared/contract';
import { clamp } from '../../shared/format';

type Paint = (height: number) => void;

/** Quanto do nível anterior sobra a cada quadro: sobe na hora e desce suave. */
const DECAY = 0.86;

/**
 * Altura do medidor na mesma escala do controle (`ganho = posição³`): um programa no volume
 * máximo chega exatamente à altura do controle.
 */
export function meterHeight(peak: number): number {
  return Math.cbrt(clamp(peak, 0, 1));
}

export function mixMeter(target: string, mix: Mix): string {
  return `${target}:${mix}`;
}

/** O prefixo separa um programa de um canal com o mesmo nome. */
export function applicationMeter(executable: string): string {
  return `app:${executable}`;
}

/** Leva os picos direto aos elementos, sem passar pelo React. */
export class MeterPainter {
  private readonly paints = new Map<string, Paint>();
  private readonly heights = new Map<string, number>();

  /** `key` vem de `mixMeter` ou de `applicationMeter`. */
  register(key: string, paint: Paint): () => void {
    this.paints.set(key, paint);
    return () => {
      this.paints.delete(key);
      this.heights.delete(key);
    };
  }

  paint(meters: Meters): void {
    this.paintTarget(MASTER, meters.master);
    for (const [id, peak] of Object.entries(meters.channels)) this.paintTarget(id, peak);
    for (const [executable, peak] of Object.entries(meters.applications)) {
      this.paintKey(applicationMeter(executable), peak);
    }
  }

  private paintTarget(target: string, peak: LevelPeak): void {
    for (const mix of MIXES) this.paintKey(mixMeter(target, mix), peak[mix]);
  }

  private paintKey(key: string, peak: number): void {
    const paint = this.paints.get(key);
    if (!paint) return;
    const falling = (this.heights.get(key) ?? 0) * DECAY;
    const height = Math.max(meterHeight(peak), falling < 0.01 ? 0 : falling);
    this.heights.set(key, height);
    paint(height);
  }
}
