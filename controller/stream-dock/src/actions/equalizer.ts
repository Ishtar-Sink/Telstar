import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import { DEFAULT_SETTINGS, readText, readTextList, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { MISSING_CHANNEL_VISUAL, OUTDATED_APP_VISUAL } from "./level-view";
import { shortenLine } from "./wrap-title";

const defaults = DEFAULT_SETTINGS.equalizer;

function chosenPresets(settings: RawSettings): string[] {
  if (readText(settings.mode, defaults.mode) === "cycle") return readTextList(settings.presets);
  const preset = readText(settings.preset, defaults.preset);
  return preset === "" ? [] : [preset];
}

/** Usa um ajuste fixo do equalizador num canal ou passa por vários, um a cada toque. */
export const equalizer: ControllerAction = {
  name: "equalizer",

  render(settings: RawSettings, { state, presets }: MixerSnapshot): KeyVisual {
    const target = readText(settings.target, defaults.target);
    if (target === "") return { title: "Escolha\no canal", state: 0 };
    const channel = state.channels.find(({ id }) => id === target);
    if (!channel) return MISSING_CHANNEL_VISUAL;
    // Um app anterior à 0.2.0 não tem equalizador.
    if (!channel.equalizer) return OUTDATED_APP_VISUAL;

    const chosen = chosenPresets(settings);
    if (chosen.length === 0) return { title: "Escolha\no ajuste", state: 0 };
    const current = channel.equalizer.preset ?? "";
    const active = chosen.includes(current);
    // Com um ajuste fixo, a tecla diz o que faz; na troca, o que está valendo.
    const cycles = readText(settings.mode, defaults.mode) === "cycle";
    const shown = cycles ? current : chosen[0];
    const missing = shown === "" ? "Personalizado" : "Ausente";
    const name = presets.find(({ id }) => id === shown)?.name ?? missing;
    return { title: `${shortenLine(channel.name)}\n${shortenLine(name)}`, state: active ? 1 : 0 };
  },

  press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
    const target = readText(settings.target, defaults.target);
    const channel = state.channels.find(({ id }) => id === target);
    const presets = chosenPresets(settings);
    const [first] = presets;
    if (!channel?.equalizer || first === undefined) return undefined;
    return presets.length === 1
      ? { type: "applyEqualizerPreset", channel: target, preset: first }
      : { type: "cycleEqualizerPreset", channel: target, presets };
  },
};
