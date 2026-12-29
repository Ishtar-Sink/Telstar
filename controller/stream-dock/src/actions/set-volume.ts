import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import { DEFAULT_SETTINGS, readInteger, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { resolveLevelTarget, type LevelTarget } from "./level-target";
import { MISSING_CHANNEL_VISUAL, toPercent } from "./level-view";

const DEFAULTS = DEFAULT_SETTINGS["set-volume"];

function readVolume(settings: RawSettings): number {
  return readInteger(settings.volume, DEFAULTS.volume, 0, 100);
}

function isAt({ levels, mix }: LevelTarget, percent: number): boolean {
  const mixes = mix === "both" ? (["monitor", "stream"] as const) : [mix];
  return mixes.every((each) => toPercent(levels[each].volume) === percent);
}

export const setVolume: ControllerAction = {
  name: "set-volume",

  render(settings: RawSettings, { state }: MixerSnapshot): KeyVisual {
    const target = resolveLevelTarget(settings, DEFAULTS, state);
    if (!target) return MISSING_CHANNEL_VISUAL;
    const volume = readVolume(settings);
    return { title: `${target.label}\n${volume}%`, state: isAt(target, volume) ? 1 : 0 };
  },

  press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, state);
    if (!target || target.isLocked) return undefined;
    const volume = readVolume(settings) / 100;
    return { type: "setVolume", target: target.id, mix: target.mix, volume };
  },
};
