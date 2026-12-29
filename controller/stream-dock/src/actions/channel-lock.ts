import { createChannelSwitch } from "./channel-switch";

export const channelLock = createChannelSwitch({
  name: "channel-lock",

  read({ locked }) {
    if (locked === undefined) return undefined;
    return { isOn: locked, status: locked ? "Bloqueado" : "Livre" };
  },

  toggle: ({ id }, isLocked) => ({ type: "setChannelLocked", id, locked: !isLocked }),
});
