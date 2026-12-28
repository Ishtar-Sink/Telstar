import { MASTER_TARGET, type MixSelection } from "./mixer/types";

/** Configurações cruas: o host devolve o que o inspetor gravou, sem garantia de tipo. */
export type RawSettings = Record<string, unknown>;

/** Valores de fábrica por ação, usados pelo plugin e mostrados pelo inspetor. */
export const DEFAULT_SETTINGS = {
  "knob-volume": { target: MASTER_TARGET, mix: "monitor", step: 2 },
  mute: { target: MASTER_TARGET, mix: "both" },
  "set-volume": { target: MASTER_TARGET, mix: "monitor", volume: 50 },
  "output-device": { mode: "fixed", device: "", alternateDevice: "" },
  "input-device": { mode: "fixed", device: "", alternateDevice: "" },
} as const;

export type ActionName = keyof typeof DEFAULT_SETTINGS;

export function readText(value: unknown, fallback: string): string {
  return typeof value === "string" && value !== "" ? value : fallback;
}

export function readInteger(value: unknown, fallback: number, min: number, max: number): number {
  const parsed = typeof value === "number" ? value : Number.parseInt(String(value), 10);
  return Number.isFinite(parsed) ? Math.min(max, Math.max(min, Math.round(parsed))) : fallback;
}

export function readMix(value: unknown, fallback: MixSelection): MixSelection {
  return value === "monitor" || value === "stream" || value === "both" ? value : fallback;
}
