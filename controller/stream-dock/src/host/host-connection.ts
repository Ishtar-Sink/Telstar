import WebSocket from "ws";
import type { Logger } from "../logger";
import type { LaunchArguments } from "./launch-arguments";

export interface HostEvent {
  event: string;
  action?: string;
  context?: string;
  payload?: { settings?: Record<string, unknown>; ticks?: number; event?: string };
}

export interface HostCommand {
  event: "setTitle" | "setImage" | "setState" | "showAlert" | "sendToPropertyInspector";
  context: string;
  action?: string;
  payload?: unknown;
}

export interface HostConnectionListener {
  onEvent(event: HostEvent): void;
  onClosed(): void;
}

/** Conexão WebSocket com o Stream Dock. */
export class HostConnection {
  private readonly socket: WebSocket;

  constructor(
    { port, pluginUuid, registerEvent }: LaunchArguments,
    listener: HostConnectionListener,
    private readonly logger: Logger,
  ) {
    this.socket = new WebSocket(`ws://127.0.0.1:${port}`);
    this.socket.on("open", () => {
      this.socket.send(JSON.stringify({ event: registerEvent, uuid: pluginUuid }));
    });
    this.socket.on("message", (data) => {
      const event = this.parse(String(data));
      if (event) listener.onEvent(event);
    });
    this.socket.on("error", (error) => logger.error(`Conexão com o Stream Dock: ${error}`));
    this.socket.on("close", () => listener.onClosed());
  }

  send(command: HostCommand): void {
    if (this.socket.readyState === WebSocket.OPEN) this.socket.send(JSON.stringify(command));
  }

  private parse(text: string): HostEvent | undefined {
    try {
      return JSON.parse(text) as HostEvent;
    } catch {
      this.logger.error(`Mensagem inválida do Stream Dock: ${text.slice(0, 200)}`);
      return undefined;
    }
  }
}
