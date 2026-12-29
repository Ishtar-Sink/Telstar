import {
  MASTER_LABEL,
  MASTER_TARGET,
  type Command,
  type MixerState,
  type MixLevels,
  type MixSelection,
} from "../mixer/types";
import { readMix, readText, type RawSettings } from "../settings";

/** O canal e a mixagem que uma ação controla, já conferidos com o estado do mixer. */
export interface LevelTarget {
  id: string;
  label: string;
  levels: MixLevels;
  isMicrophone: boolean;
  /** O app recusa mudar o volume; o mudo continua valendo. */
  isLocked: boolean;
  mix: MixSelection;
  /** Mixagem cujo volume e mudo a tecla mostra. */
  shownMix: MixSelection;
}

interface LevelDefaults {
  target: string;
  mix: MixSelection;
}

/** `undefined` quando o canal escolhido não existe mais. */
export function resolveLevelTarget(
  settings: RawSettings,
  defaults: LevelDefaults,
  state: MixerState,
): LevelTarget | undefined {
  const id = readText(settings.target, defaults.target);
  const channel = state.channels.find((it) => it.id === id);
  if (!channel && id !== MASTER_TARGET) return undefined;

  const isMicrophone = channel?.kind === "microphone";
  const mix = readMix(settings.mix, defaultMix(defaults.mix, isMicrophone));
  return {
    id,
    label: channel?.name ?? MASTER_LABEL,
    levels: channel?.levels ?? state.master,
    isMicrophone,
    isLocked: channel?.locked ?? false,
    mix,
    shownMix: isMicrophone && mix === "both" ? "stream" : mix,
  };
}

/** No microfone, a mixagem do usuário é o retorno da própria voz: só muda se ele a escolher. */
export function defaultMix(mix: MixSelection, isMicrophone: boolean): MixSelection {
  return isMicrophone ? "stream" : mix;
}

export function toggleMute({ id, levels, isMicrophone, mix }: LevelTarget): Command {
  if (isMicrophone && mix === "both") {
    // Silencia tudo, mas ao voltar deixa o retorno mudo: ninguém pediu para ouvir a própria voz.
    return levels.stream.muted
      ? { type: "setMuted", target: id, mix: "stream", muted: false }
      : { type: "setMuted", target: id, mix: "both", muted: true };
  }
  return { type: "toggleMuted", target: id, mix };
}
