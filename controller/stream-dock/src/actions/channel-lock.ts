import type { Channel } from "../mixer/types";
import { DEFAULT_SETTINGS, readMix, type RawSettings } from "../settings";
import { createChannelSwitch } from "./channel-switch";
import { defaultMix, isLocked } from "./level-target";

function mixOf({ kind }: Channel, settings: RawSettings) {
  const fallback = defaultMix(DEFAULT_SETTINGS["channel-lock"].mix, kind === "microphone");
  return readMix(settings.mix, fallback);
}

export const channelLock = createChannelSwitch({
  name: "channel-lock",

  read(channel, settings) {
    const isOn = isLocked(channel.levels, mixOf(channel, settings));
    return isOn === undefined ? undefined : { isOn, status: isOn ? "Bloqueado" : "Livre" };
  },

  toggle(channel, isOn, settings) {
    const mix = mixOf(channel, settings);
    return { type: "setVolumeLocked", target: channel.id, mix, locked: !isOn };
  },
});
