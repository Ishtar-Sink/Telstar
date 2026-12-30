import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import type { RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { OUTDATED_APP_VISUAL } from "./level-view";

/** Liga e desliga a mixagem Live do app inteiro. */
export const streamerMode: ControllerAction = {
  name: "streamer-mode",

  render(_: RawSettings, { state: { streamerMode: isOn } }: MixerSnapshot): KeyVisual {
    if (isOn === undefined) return OUTDATED_APP_VISUAL;
    return { title: `Streamer\n${isOn ? "Ligado" : "Desligado"}`, state: isOn ? 1 : 0 };
  },

  press(_: RawSettings, { state: { streamerMode: isOn } }: MixerSnapshot): Command | undefined {
    return isOn === undefined ? undefined : { type: "setStreamerMode", enabled: !isOn };
  },
};
