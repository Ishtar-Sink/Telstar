import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Channel, Command, MixerState } from "../mixer/types";
import { readText, type ActionName, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { MISSING_CHANNEL_VISUAL } from "./level-view";
import { shortenLine } from "./wrap-title";

interface SwitchState {
  isOn: boolean;
  /** Segunda linha da tecla. */
  status: string;
}

interface ChannelSwitch {
  name: Extract<ActionName, "leveling" | "surround" | "channel-lock">;
  /** Quando não há o que ligar, o que a tecla mostra no lugar. */
  read(channel: Channel, settings: RawSettings, state: MixerState): SwitchState | KeyVisual;
  toggle(channel: Channel, isOn: boolean, settings: RawSettings): Command;
}

/** Ação que liga e desliga um recurso de um canal. */
export function createChannelSwitch({ name, read, toggle }: ChannelSwitch): ControllerAction {
  return {
    name,

    render(settings: RawSettings, { state }: MixerSnapshot): KeyVisual {
      const target = readText(settings.target, "");
      if (target === "") return { title: "Escolha\no canal", state: 0 };
      const channel = state.channels.find(({ id }) => id === target);
      if (!channel) return MISSING_CHANNEL_VISUAL;
      const current = read(channel, settings, state);
      if (!("isOn" in current)) return current;
      const title = `${shortenLine(channel.name)}\n${current.status}`;
      return { title, state: current.isOn ? 1 : 0 };
    },

    press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
      const channel = state.channels.find(({ id }) => id === readText(settings.target, ""));
      const current = channel && read(channel, settings, state);
      return current && "isOn" in current ? toggle(channel, current.isOn, settings) : undefined;
    },
  };
}
