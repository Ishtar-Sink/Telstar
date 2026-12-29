import { findAction } from "./actions";
import { OFFLINE_VISUAL, type ControllerAction } from "./actions/action";
import type { HostCommand, HostEvent } from "./host/host-connection";
import type { KeyDisplay } from "./host/key-display";
import { buildOptions } from "./inspector-options";
import type { Logger } from "./logger";
import { isTurn } from "./mixer/command-queue";
import type { MixerClient } from "./mixer/mixer-client";
import type { Command } from "./mixer/types";
import type { RawSettings } from "./settings";

interface Key {
  action: ControllerAction;
  settings: RawSettings;
}

interface OpenInspector {
  context: string;
  action: string;
  sentOptions: string;
}

type Mixer = Pick<MixerClient, "snapshot" | "execute" | "refreshDevices" | "refreshApplications">;

/** Liga os eventos do Stream Dock ao mixer e o estado do mixer às teclas visíveis. */
export class Plugin {
  private readonly keys = new Map<string, Key>();
  private inspector: OpenInspector | undefined;

  constructor(
    private readonly mixer: Mixer,
    private readonly display: KeyDisplay,
    private readonly send: (command: HostCommand) => void,
    private readonly logger: Logger,
  ) {}

  handleMixerChange(): void {
    for (const [context, key] of this.keys) this.render(context, key);
    this.updateInspector();
  }

  handleHostEvent({ event, action: uuid = "", context = "", payload = {} }: HostEvent): void {
    switch (event) {
      case "willAppear":
        this.display.forget(context);
        return this.updateKey(context, uuid, payload.settings);
      case "didReceiveSettings":
        return this.updateKey(context, uuid, payload.settings);
      case "willDisappear":
        this.keys.delete(context);
        return this.display.forget(context);
      case "keyDown":
      case "dialDown":
        return this.press(context, uuid, payload.settings);
      case "dialRotate":
        return this.rotate(context, uuid, payload.settings, payload.ticks ?? 0);
      case "sendToPlugin":
        if (payload.event === "getOptions") this.openInspector(context, uuid);
        return;
      case "propertyInspectorDidDisappear":
        // Ao trocar de tecla, o inspetor novo pode chegar antes do adeus do antigo.
        if (this.inspector?.context === context) this.inspector = undefined;
        return;
    }
  }

  private updateKey(context: string, uuid: string, settings: RawSettings | undefined): void {
    const key = this.resolveKey(context, uuid, settings);
    if (!key) return;
    this.keys.set(context, key);
    this.render(context, key);
  }

  /** O evento traz as configurações da vez; sem elas, valem as últimas conhecidas. */
  private resolveKey(
    context: string,
    uuid: string,
    settings: RawSettings | undefined,
  ): Key | undefined {
    const known = this.keys.get(context);
    const action = findAction(uuid) ?? known?.action;
    return action && { action, settings: settings ?? known?.settings ?? {} };
  }

  private render(context: string, { action, settings }: Key): void {
    const { snapshot } = this.mixer;
    this.display.show(context, snapshot ? action.render(settings, snapshot) : OFFLINE_VISUAL);
  }

  private press(context: string, uuid: string, settings: RawSettings | undefined): void {
    const key = this.resolveKey(context, uuid, settings);
    if (!key) return;
    const { snapshot } = this.mixer;
    const command = snapshot && key.action.press(key.settings, snapshot);
    if (command) this.execute(context, command);
    else this.send({ event: "showAlert", context });
  }

  private rotate(
    context: string,
    uuid: string,
    settings: RawSettings | undefined,
    ticks: number,
  ): void {
    // Sem aviso com o app fechado: a tecla já mostra isso, e um giro viraria dezenas de alertas.
    const { snapshot } = this.mixer;
    if (!snapshot) return;
    const key = this.resolveKey(context, uuid, settings);
    const command = key?.action.rotate?.(key.settings, snapshot, ticks);
    if (command) this.execute(context, command);
  }

  private execute(context: string, command: Command): void {
    this.mixer.execute(command).catch((error: unknown) => {
      this.logger.error(`Falha em ${command.type}: ${error}`);
      if (!isTurn(command)) this.send({ event: "showAlert", context });
    });
  }

  private openInspector(context: string, action: string): void {
    this.inspector = { context, action, sentOptions: "" };
    this.updateInspector();
    // Um fone ligado ou um programa aberto há pouco precisa aparecer na lista.
    if (!this.mixer.snapshot) return;
    void this.mixer.refreshDevices();
    void this.mixer.refreshApplications();
  }

  private updateInspector(): void {
    if (!this.inspector) return;
    const { context, action, sentOptions } = this.inspector;
    const options = buildOptions(this.mixer.snapshot);
    const serialized = JSON.stringify(options);
    if (serialized === sentOptions) return;
    this.inspector.sentOptions = serialized;
    this.send({ event: "sendToPropertyInspector", action, context, payload: options });
  }
}
