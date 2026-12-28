import type { MixerSnapshot } from "../mixer/mixer-client";
import type { Command } from "../mixer/types";
import type { ActionName, RawSettings } from "../settings";

export type KeyImage =
  | "microphone"
  | "microphone-muted"
  | "offline";

export interface KeyVisual {
  title: string;
  /** Índice do estado declarado no manifesto. */
  state: 0 | 1;
  /** Troca o ícone do estado. Sem ele, vale o do manifesto. */
  image?: KeyImage;
}

/**
 * Uma ação do controlador, sem E/S: diz como a tecla aparece e que comando cada gesto pede.
 * Sem comando, o gesto não tem como ser atendido (canal removido, dispositivo não escolhido).
 */
export interface ControllerAction {
  readonly name: ActionName;
  render(settings: RawSettings, mixer: MixerSnapshot): KeyVisual;
  press(settings: RawSettings, mixer: MixerSnapshot): Command | undefined;
  rotate?(settings: RawSettings, mixer: MixerSnapshot, ticks: number): Command | undefined;
}

export const OFFLINE_VISUAL: KeyVisual = { title: "App\nfechado", state: 0, image: "offline" };
