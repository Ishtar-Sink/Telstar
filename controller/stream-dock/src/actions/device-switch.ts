import { shortDeviceName } from "../mixer/devices";
import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command, SwitchableRole } from "../mixer/types";
import { DEFAULT_SETTINGS, readText, type ActionName, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { wrapTitle } from "./wrap-title";

interface DeviceSwitch {
  name: Extract<ActionName, "output-device" | "input-device">;
  role: SwitchableRole;
  unsetTitle: string;
  missingTitle: string;
}

/** Ação que usa um dispositivo fixo ou alterna entre dois, para um papel do mixer. */
export function createDeviceSwitch(options: DeviceSwitch): ControllerAction {
  const { name, role, unsetTitle, missingTitle } = options;
  const defaults = DEFAULT_SETTINGS[name];

  function chosenDevices(settings: RawSettings): string[] {
    const cycles = readText(settings.mode, defaults.mode) === "cycle";
    const device = readText(settings.device, defaults.device);
    const alternate = readText(settings.alternateDevice, defaults.alternateDevice);
    return [device, cycles ? alternate : ""].filter((id) => id !== "");
  }

  return {
    name,

    render(settings: RawSettings, { state, devices }: MixerSnapshot): KeyVisual {
      const chosen = chosenDevices(settings);
      if (chosen.length === 0) return { title: unsetTitle, state: 0 };
      const current = state.devices[role] ?? "";
      const active = chosen.includes(current);
      const shown = active ? current : chosen[0];
      const device = devices.find(({ id }) => id === shown);
      return {
        title: device ? wrapTitle(shortDeviceName(device.name)) : missingTitle,
        state: active ? 1 : 0,
      };
    },

    press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
      const chosen = chosenDevices(settings);
      const next = chosen.find((id) => id !== state.devices[role]) ?? chosen[0];
      return next === undefined ? undefined : { type: "setDevice", role, device: next };
    },
  };
}
