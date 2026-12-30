import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import { DEFAULT_SETTINGS, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { resolveLevelTarget, toggleMute } from "./level-target";
import { isMuted, missingTargetVisual, muteText } from "./level-view";

const DEFAULTS = DEFAULT_SETTINGS.mute;

export const mute: ControllerAction = {
  name: "mute",

  render(settings: RawSettings, mixer: MixerSnapshot): KeyVisual {
    const target = resolveLevelTarget(settings, DEFAULTS, mixer);
    if (!target) return missingTargetVisual(settings, mixer);
    const muted = isMuted(target);
    const status = muteText(target);
    return {
      title: status ? `${target.label}\n${status}` : target.label,
      state: muted ? 1 : 0,
      ...(target.isMicrophone && { image: muted ? "microphone-muted" : "microphone" }),
    };
  },

  press(settings: RawSettings, mixer: MixerSnapshot): Command | undefined {
    const target = resolveLevelTarget(settings, DEFAULTS, mixer);
    return target && toggleMute(target);
  },
};
