import type { OptionsMessage } from "./inspector-protocol";
import { physicalDevices } from "./mixer/devices";
import type { MixerSnapshot } from "./mixer/mixer-client";
import { MASTER_LABEL, MASTER_TARGET } from "./mixer/types";
import { PRODUCT_NAME } from "./product";

export function buildOptions(mixer: MixerSnapshot | undefined): OptionsMessage {
  const master = { id: MASTER_TARGET, name: MASTER_LABEL, isMicrophone: false };
  if (!mixer) {
    const notice = `O ${PRODUCT_NAME} está fechado. Abra o app para ver os canais e os dispositivos.`;
    return {
      event: "options",
      notice,
      targets: [master],
      channels: [],
      presets: [],
      outputs: [],
      inputs: [],
    };
  }
  const channels = mixer.state.channels.map(({ id, name, kind }) => ({
    id,
    name,
    isMicrophone: kind === "microphone",
  }));
  return {
    event: "options",
    notice: "",
    targets: [master, ...channels],
    channels: channels.map(({ id, name }) => ({ id, name })),
    presets: mixer.presets.map(({ id, name }) => ({ id, name })),
    outputs: listDevices(mixer, "output"),
    inputs: listDevices(mixer, "input"),
  };
}

function listDevices(mixer: MixerSnapshot, direction: "output" | "input") {
  return physicalDevices(mixer, direction).map(({ id, name }) => ({ id, name }));
}
