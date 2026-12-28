import { createDeviceSwitch } from "./device-switch";

export const outputDevice = createDeviceSwitch({
  name: "output-device",
  role: "monitor",
  unsetTitle: "Escolha\na saída",
  missingTitle: "Saída\nausente",
});
