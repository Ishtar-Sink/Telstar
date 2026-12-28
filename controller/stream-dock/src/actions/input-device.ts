import { createDeviceSwitch } from "./device-switch";

export const inputDevice = createDeviceSwitch({
  name: "input-device",
  role: "microphone",
  unsetTitle: "Escolha\no microfone",
  missingTitle: "Microfone\nausente",
});
