import type { OptionsMessage, OptionsRequest } from "../inspector-protocol";
import type { RawSettings } from "../settings";
import { SettingsForm } from "./form";

interface HostMessage {
  event: string;
  payload?: { settings?: RawSettings } & Partial<OptionsMessage>;
}

/** Ponto de entrada que o host chama ao abrir o inspetor; o nome é o da API do Stream Deck. */
function connectElgatoStreamDeckSocket(
  port: string,
  uuid: string,
  registerEvent: string,
  _info: string,
  actionInfo: string,
): void {
  const { action, payload } = JSON.parse(actionInfo) as {
    action: string;
    payload?: { settings?: RawSettings };
  };
  const socket = new WebSocket(`ws://127.0.0.1:${port}`);
  const send = (message: object): void => socket.send(JSON.stringify(message));

  const form = new SettingsForm(document, (settings) =>
    send({ event: "setSettings", action, context: uuid, payload: settings }),
  );
  form.showSettings(payload?.settings ?? {});

  socket.onopen = () => {
    const request: OptionsRequest = { event: "getOptions" };
    send({ event: registerEvent, uuid });
    send({ event: "getSettings", action, context: uuid });
    send({ event: "sendToPlugin", action, context: uuid, payload: request });
  };
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(String(data)) as HostMessage;
    if (message.event === "didReceiveSettings" && message.payload?.settings) {
      form.showSettings(message.payload.settings);
    }
    if (message.event === "sendToPropertyInspector" && message.payload?.event === "options") {
      form.showOptions(message.payload as OptionsMessage);
    }
  };
}

Object.assign(window, { connectElgatoStreamDeckSocket });
