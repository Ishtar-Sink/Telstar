import type { ControllerAction } from "./action";
import { inputDevice } from "./input-device";
import { knobVolume } from "./knob-volume";
import { mute } from "./mute";
import { outputDevice } from "./output-device";
import { setVolume } from "./set-volume";

const ACTIONS: ControllerAction[] = [knobVolume, mute, setVolume, outputDevice, inputDevice];

/** Acha a ação pelo UUID completo que o host envia (`<plugin>.<ação>`). */
export function findAction(uuid: string): ControllerAction | undefined {
  return ACTIONS.find(({ name }) => uuid.endsWith(`.${name}`));
}
