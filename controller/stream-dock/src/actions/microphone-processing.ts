import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command, MicrophoneProcessing } from "../mixer/types";
import { DEFAULT_SETTINGS, readText, type RawSettings } from "../settings";
import type { ControllerAction, KeyVisual } from "./action";
import { OUTDATED_APP_VISUAL } from "./level-view";

interface Control {
  render(microphone: MicrophoneProcessing): KeyVisual;
  /** Só o que muda; `undefined` quando o app não tem o recurso. */
  change(microphone: MicrophoneProcessing): Partial<MicrophoneProcessing> | undefined;
}

const suppression: Control = {
  render: ({ noiseSuppression: isOn }) => ({
    title: `Ruído\n${isOn ? "Reduzido" : "Original"}`,
    state: isOn ? 1 : 0,
  }),
  change: ({ noiseSuppression }) => ({ noiseSuppression: !noiseSuppression }),
};

type SuppressionModel = NonNullable<MicrophoneProcessing["suppressionModel"]>;

const MODEL_NAMES: Record<SuppressionModel, string> = {
  light: "Leve",
  advanced: "Avançada",
  nvidia: "NVIDIA",
};

/** Alterna entre a redução leve e outra. */
const modelSwitch = (heavy: SuppressionModel): Control => ({
  render({ noiseSuppression, suppressionModel }) {
    if (!suppressionModel) return OUTDATED_APP_VISUAL;
    if (!noiseSuppression) return { title: "Redução\nDesligada", state: 0 };
    return { title: `Redução\n${MODEL_NAMES[suppressionModel]}`, state: 1 };
  },
  change({ noiseSuppression, suppressionModel }) {
    if (!suppressionModel) return undefined;
    // Com a redução desligada, o tipo não se ouve: o primeiro toque a liga como estava.
    if (!noiseSuppression) return { noiseSuppression: true };
    return { suppressionModel: suppressionModel === heavy ? "light" : heavy };
  },
});

const gate: Control = {
  render: ({ gateEnabled: isOn }) => ({
    title: `Entre falas\n${isOn ? "Silêncio" : "Aberto"}`,
    state: isOn ? 1 : 0,
  }),
  change: ({ gateEnabled }) => ({ gateEnabled: !gateEnabled }),
};

const CONTROLS: Record<string, Control> = {
  suppression,
  model: modelSwitch("advanced"),
  "model-nvidia": modelSwitch("nvidia"),
  gate,
};

function chosenControl(settings: RawSettings): Control {
  const name = readText(settings.control, DEFAULT_SETTINGS["microphone-processing"].control);
  return CONTROLS[name] ?? suppression;
}

/** Liga e desliga a redução de ruído, troca o tipo dela ou silencia entre as falas. */
export const microphoneProcessing: ControllerAction = {
  name: "microphone-processing",

  render(settings: RawSettings, { state }: MixerSnapshot): KeyVisual {
    return chosenControl(settings).render(state.microphone);
  },

  press(settings: RawSettings, { state }: MixerSnapshot): Command | undefined {
    const change = chosenControl(settings).change(state.microphone);
    return (
      change && { type: "setMicrophoneProcessing", settings: { ...state.microphone, ...change } }
    );
  },
};
