import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import { DEFAULT_SETTINGS, readInteger, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { resolveLevelTarget, toggleMute } from "./level-target";
import { isMuted, MISSING_CHANNEL_VISUAL, muteText, volumePercent } from "./level-view";

const DEFAULTS = DEFAULT_SETTINGS["knob-volume"];

export const knobVolume: ControllerAction = {
  name: "knob-volume",

  render(settings: RawSettings, { state }: MixerSnapshot): KeyVisual {
    const target = resolveLevelTarget(settings, DEFAULTS, state);
    if (!target) return MISSING_CHANNEL_VISUAL;
    const status = muteText(target) ?? `${volumePercent(target)}%`;
    return { title: `${target.label}\n${status}`, state: isMuted(target) ? 1 : 0 };
  },

  press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, state);
    return target && toggleMute(target);
  },

  rotate(settings: RawSettings, { state }: MixerSnapshot, ticks: number): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, state);
    if (!target || target.isLocked || !Number.isFinite(ticks) || ticks === 0) return undefined;
    const step = readInteger(settings.step, DEFAULTS.step, 1, 100);
    return { type: "adjustVolume", target: target.id, mix: target.mix, delta: (ticks * step) / 100 };
  },
};
