import { DEFAULT_SETTINGS, readInteger } from "../settings";
import { createChannelSwitch } from "./channel-switch";
import { OUTDATED_APP_VISUAL, toPercent } from "./level-view";

/** Desliga o nivelador ou o liga com a força da tecla. */
export const leveling = createChannelSwitch({
  name: "leveling",

  read({ leveling: strength }) {
    if (strength === undefined) return OUTDATED_APP_VISUAL;
    const isOn = strength > 0;
    return { isOn, status: isOn ? `${toPercent(strength)}%` : "Desligado" };
  },

  toggle({ id }, isOn, settings) {
    const chosen = readInteger(settings.strength, DEFAULT_SETTINGS.leveling.strength, 1, 100);
    return { type: "setLeveling", channel: id, strength: isOn ? 0 : chosen / 100 };
  },
});
