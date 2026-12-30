import type { Channel } from "../mixer/types";
import { DEFAULT_SETTINGS, readMix, type RawSettings } from "../settings";
import { createChannelSwitch } from "./channel-switch";
import { availableMix, defaultMix, isLocked } from "./level-target";
import { OUTDATED_APP_VISUAL, STREAMER_ONLY_VISUAL } from "./level-view";

function mixOf({ kind }: Channel, settings: RawSettings) {
  const fallback = defaultMix(DEFAULT_SETTINGS["channel-lock"].mix, kind === "microphone");
  return readMix(settings.mix, fallback);
}

export const channelLock = createChannelSwitch({
  name: "channel-lock",

  read(channel, settings, state) {
    const mix = availableMix(state, mixOf(channel, settings), channel.kind === "microphone");
    if (!mix) return STREAMER_ONLY_VISUAL;
    const isOn = isLocked(channel.levels, mix);
    if (isOn === undefined) return OUTDATED_APP_VISUAL;
    return { isOn, status: isOn ? "Bloqueado" : "Livre" };
  },

  toggle(channel, isOn, settings) {
    const mix = mixOf(channel, settings);
    return { type: "setVolumeLocked", target: channel.id, mix, locked: !isOn };
  },
});
