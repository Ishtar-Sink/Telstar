import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import { DEFAULT_SETTINGS, readInteger, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { adjustVolume, resolveLevelTarget, toggleMute } from "./level-target";
import { isMuted, missingTargetVisual, muteText, volumePercent } from "./level-view";

const DEFAULTS = DEFAULT_SETTINGS["knob-volume"];

export const knobVolume: ControllerAction = {
  name: "knob-volume",

  render(settings: RawSettings, mixer: MixerSnapshot): KeyVisual {
    const target = resolveLevelTarget(settings, DEFAULTS, mixer);
    if (!target) return missingTargetVisual(settings, mixer);
    const status = muteText(target) ?? `${volumePercent(target)}%`;
    return { title: `${target.label}\n${status}`, state: isMuted(target) ? 1 : 0 };
  },

  press(settings: RawSettings, mixer: MixerSnapshot): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, mixer);
    return target && toggleMute(target);
  },

  rotate(settings: RawSettings, mixer: MixerSnapshot, ticks: number): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, mixer);
    if (!target || target.isLocked || !Number.isFinite(ticks) || ticks === 0) return undefined;
    const step = readInteger(settings.step, DEFAULTS.step, 1, 100);
    return adjustVolume(target, (ticks * step) / 100);
  },
};
