import type { MixerSnapshot } from "./mixer-client";
import type { AudioDevice } from "./types";

const KNOWN_CABLES = /virtual cable|vb-audio|voicemeeter|steelseries sonar/i;
const GENERIC_NAME = /^(alto-falantes|fones?|microfone|speakers?|headphones?|headset|microphone)\b/i;

/**
 * Dispositivos de verdade numa direção, sem os cabos virtuais: ouvir por um cabo daria em silêncio,
 * e captar dele daria em eco.
 */
export function physicalDevices(
  { state, devices }: MixerSnapshot,
  direction: AudioDevice["direction"],
): AudioDevice[] {
  const { sink, stream, virtualMicrophone, calls } = state.devices;
  const cables = devices.filter(({ id }) => [sink, stream, virtualMicrophone, calls].includes(id));
  // As duas pontas de um cabo têm IDs diferentes; o que elas compartilham é o nome do adaptador.
  const adapters = cables.map(({ name }) => adapterName(name)).filter((name) => name !== undefined);
  return devices.filter(
    (device) =>
      device.direction === direction &&
      !cables.includes(device) &&
      !KNOWN_CABLES.test(device.name) &&
      !adapters.includes(adapterName(device.name) ?? ""),
  );
}

/** Nome que distingue o aparelho: o Windows chama quase todos de "Alto-falantes (aparelho)". */
export function shortDeviceName(name: string): string {
  return (GENERIC_NAME.test(name) && adapterName(name)) || name;
}

function adapterName(name: string): string | undefined {
  return /\((.+)\)\s*$/.exec(name)?.[1];
}
