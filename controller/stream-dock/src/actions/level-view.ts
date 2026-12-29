import { readApplicationTarget } from "../mixer/applications";
import { readText, type RawSettings } from "../settings";
import type { KeyVisual } from "./action";
import type { LevelTarget } from "./level-target";

export const MISSING_CHANNEL_VISUAL: KeyVisual = { title: "Canal\nremovido", state: 0 };
export const OUTDATED_APP_VISUAL: KeyVisual = { title: "Atualize\no app", state: 0 };

/** O que mostrar quando o alvo não pôde ser resolvido. */
export function missingTargetVisual(settings: RawSettings): KeyVisual {
  const isApplication = readApplicationTarget(readText(settings.target, "")) !== undefined;
  return isApplication ? OUTDATED_APP_VISUAL : MISSING_CHANNEL_VISUAL;
}

/** Mudo só quando todas as mixagens mostradas estão mudas, a mesma regra do comando. */
export function isMuted({ levels, shownMix }: LevelTarget): boolean {
  if (shownMix === "both") return levels.monitor.muted && levels.stream.muted;
  return levels[shownMix].muted;
}

export function muteText(target: LevelTarget): string | undefined {
  if (isMuted(target)) return "Mudo";
  if (target.shownMix !== "both") return undefined;
  if (target.levels.monitor.muted) return "Mudo: Você";
  if (target.levels.stream.muted) return "Mudo: Live";
  return undefined;
}

export function volumePercent({ levels, shownMix }: LevelTarget): number {
  // Com as duas mixagens, mostra a do usuário, como a sobreposição do app.
  return toPercent(levels[shownMix === "stream" ? "stream" : "monitor"].volume);
}

export function toPercent(volume: number): number {
  return Math.round(volume * 100);
}
