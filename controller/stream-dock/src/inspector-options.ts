import type { OptionsMessage } from "./inspector-protocol";
import { applicationName, applicationTarget, knownApplications } from "./mixer/applications";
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
      applications: [],
      channels: [],
      applicationChannels: [],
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
    applications: listApplications(mixer),
    channels: channels.map(({ id, name }) => ({ id, name })),
    applicationChannels: channels
      .filter(({ isMicrophone }) => !isMicrophone)
      .map(({ id, name }) => ({ id, name })),
    presets: mixer.presets.map(({ id, name }) => ({ id, name })),
    outputs: listDevices(mixer, "output"),
    inputs: listDevices(mixer, "input"),
  };
}

/** Vazia num app anterior à 0.6.0, que não controla programas. */
function listApplications(mixer: MixerSnapshot) {
  if (!mixer.state.applicationLevels) return [];
  return knownApplications(mixer)
    .map((executable) => ({
      id: applicationTarget(executable),
      name: applicationName(mixer, executable),
    }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

function listDevices(mixer: MixerSnapshot, direction: "output" | "input") {
  return physicalDevices(mixer, direction).map(({ id, name }) => ({ id, name }));
}
