import { createChannelSwitch } from "./channel-switch";
import { OUTDATED_APP_VISUAL } from "./level-view";

/** Liga e desliga o surround em fones de um canal. */
export const surround = createChannelSwitch({
  name: "surround",

  read({ surround: isOn }) {
    if (isOn === undefined) return OUTDATED_APP_VISUAL;
    return { isOn, status: isOn ? "Surround" : "Estéreo" };
  },

  toggle({ id }, isOn) {
    return { type: "setSurround", channel: id, enabled: !isOn };
  },
});
