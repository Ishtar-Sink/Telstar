import type { MixerSnapshot } from "./mixer-client";
import { CALLS, SYSTEM_SOUNDS } from "./types";

const TARGET_PREFIX = "app:";

/** Alvo de uma tecla que controla um programa em vez de um canal. */
export function applicationTarget(executable: string): string {
  return `${TARGET_PREFIX}${executable}`;
}

/** O executável do alvo, ou `undefined` quando ele é um canal ou o geral. */
export function readApplicationTarget(target: string): string | undefined {
  return target.startsWith(TARGET_PREFIX) ? target.slice(TARGET_PREFIX.length) : undefined;
}

/** Os programas abertos e os que o app conhece por terem canal, nome ou volume próprio. */
export function knownApplications({ state, applications }: MixerSnapshot): string[] {
  const { routes, applicationNames, applicationLevels } = state;
  const open = applications.map(({ executable }) => executable);
  const configured = [routes, applicationNames, applicationLevels].flatMap((it) =>
    Object.keys(it ?? {}),
  );
  return [...new Set([...open, ...configured])];
}

/** O nome dado pelo usuário, o que o programa informa ou, com ele fechado, o do executável. */
export function applicationName(
  { state, applications }: MixerSnapshot,
  executable: string,
): string {
  const open = applications.find((it) => it.executable === executable);
  return state.applicationNames?.[executable] ?? open?.displayName ?? executableName(executable);
}

/** `Discord` para `discord.exe`. */
export function executableName(executable: string): string {
  if (executable === SYSTEM_SOUNDS) return "Sons do sistema";
  if (executable === CALLS) return "Chamadas";
  const name = executable.replace(/\.exe$/, "");
  return name.charAt(0).toUpperCase() + name.slice(1);
}
