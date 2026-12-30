import type { ControllerAction } from "./action";
import { channelLock } from "./channel-lock";
import { equalizer } from "./equalizer";
import { inputDevice } from "./input-device";
import { knobVolume } from "./knob-volume";
import { leveling } from "./leveling";
import { microphoneProcessing } from "./microphone-processing";
import { mute } from "./mute";
import { outputDevice } from "./output-device";
import { setVolume } from "./set-volume";
import { streamerMode } from "./streamer-mode";
import { surround } from "./surround";

const ACTIONS: ControllerAction[] = [
  knobVolume,
  mute,
  setVolume,
  outputDevice,
  inputDevice,
  equalizer,
  leveling,
  surround,
  microphoneProcessing,
  channelLock,
  streamerMode,
];

/** Acha a ação pelo UUID completo que o host envia (`<plugin>.<ação>`). */
export function findAction(uuid: string): ControllerAction | undefined {
  return ACTIONS.find(({ name }) => uuid.endsWith(`.${name}`));
}
