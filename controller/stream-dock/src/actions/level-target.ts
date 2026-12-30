import { applicationName, readApplicationTarget } from "../mixer/applications";
import type { MixerSnapshot } from "../mixer/mixer-client";
import {
  MASTER_LABEL,
  MASTER_TARGET,
  type Command,
  type Level,
  type MixLevels,
  type MixSelection,
  type MixerState,
} from "../mixer/types";
import { readMix, readText, type RawSettings } from "../settings";
import { shortenLine } from "./wrap-title";

/** O que uma ação controla, já conferido com o estado do mixer: um canal, o geral ou um programa. */
export interface LevelTarget {
  id: string;
  /** Presente quando o alvo é um programa. */
  executable?: string;
  label: string;
  levels: MixLevels;
  isMicrophone: boolean;
  /** Nenhuma das mixagens escolhidas pode mudar de volume; o mudo continua valendo. */
  isLocked: boolean;
  mix: MixSelection;
  /** Mixagem cujo volume e mudo a tecla mostra. */
  shownMix: MixSelection;
}

interface LevelDefaults {
  target: string;
  mix: MixSelection;
}

const FULL_LEVEL: Level = { volume: 1, muted: false };

/** `undefined` quando não há o que controlar; `missingTargetVisual` diz por quê. */
export function resolveLevelTarget(
  settings: RawSettings,
  defaults: LevelDefaults,
  mixer: MixerSnapshot,
): LevelTarget | undefined {
  const id = readText(settings.target, defaults.target);
  const executable = readApplicationTarget(id);
  if (executable !== undefined) return resolveApplication(id, executable, mixer);

  const { state } = mixer;
  const channel = state.channels.find((it) => it.id === id);
  if (!channel && id !== MASTER_TARGET) return undefined;

  const isMicrophone = channel?.kind === "microphone";
  const requested = readMix(settings.mix, defaultMix(defaults.mix, isMicrophone));
  const mix = availableMix(state, requested, isMicrophone);
  if (!mix) return undefined;
  const levels = channel?.levels ?? state.master;
  return {
    id,
    label: channel?.name ?? MASTER_LABEL,
    levels,
    isMicrophone,
    isLocked: isLocked(levels, mix) ?? false,
    mix,
    shownMix: isMicrophone && mix === "both" ? "stream" : mix,
  };
}

function resolveApplication(
  id: string,
  executable: string,
  mixer: MixerSnapshot,
): LevelTarget | undefined {
  const { applicationLevels } = mixer.state;
  if (!applicationLevels) return undefined;
  const level = applicationLevels[executable] ?? FULL_LEVEL;
  return {
    id,
    executable,
    label: shortenLine(applicationName(mixer, executable)),
    levels: { monitor: level, stream: level },
    isMicrophone: false,
    isLocked: false,
    mix: "both",
    shownMix: "both",
  };
}

/**
 * Fora do modo streamer, cada canal tem uma mixagem só: "Ambas" vale para ela, e quem escolheu a
 * outra fica sem o que controlar.
 */
export function availableMix(
  { streamerMode }: MixerState,
  requested: MixSelection,
  isMicrophone: boolean,
): MixSelection | undefined {
  if (streamerMode !== false) return requested;
  const only = isMicrophone ? "stream" : "monitor";
  return requested === "both" || requested === only ? only : undefined;
}

/** Só com todas as mixagens escolhidas bloqueadas. `undefined` num app sem bloqueio por mixagem. */
export function isLocked(levels: MixLevels, mix: MixSelection): boolean | undefined {
  if (levels.monitor.locked === undefined) return undefined;
  const mixes = mix === "both" ? (["monitor", "stream"] as const) : [mix];
  return mixes.every((each) => levels[each].locked);
}

/** No microfone, a mixagem do usuário é o retorno da própria voz: só muda se ele a escolher. */
export function defaultMix(mix: MixSelection, isMicrophone: boolean): MixSelection {
  return isMicrophone ? "stream" : mix;
}

export function toggleMute({ id, executable, levels, isMicrophone, mix }: LevelTarget): Command {
  if (executable !== undefined) return { type: "toggleApplicationMuted", executable };
  if (isMicrophone && mix === "both") {
    // Silencia tudo, mas ao voltar deixa o retorno mudo: ninguém pediu para ouvir a própria voz.
    return levels.stream.muted
      ? { type: "setMuted", target: id, mix: "stream", muted: false }
      : { type: "setMuted", target: id, mix: "both", muted: true };
  }
  return { type: "toggleMuted", target: id, mix };
}

export function adjustVolume({ id, executable, mix }: LevelTarget, delta: number): Command {
  return executable === undefined
    ? { type: "adjustVolume", target: id, mix, delta }
    : { type: "adjustApplicationVolume", executable, delta };
}

export function setVolumeTo({ id, executable, mix }: LevelTarget, volume: number): Command {
  return executable === undefined
    ? { type: "setVolume", target: id, mix, volume }
    : { type: "setApplicationVolume", executable, volume };
}
