import { createServer, type IncomingHttpHeaders, type Server, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import type { ApplicationCommand, Command, MixerState } from "../src/mixer/types";
import { APPLICATIONS, createState, DEVICES, PRESETS } from "./fixtures";

/** API do mixer de mentira, com as mesmas recusas de `Host` e `Origin` da verdadeira. */
export class FakeMixer {
  state: MixerState = createState();
  readonly commands: Command[] = [];
  readonly requests: { url: string; headers: IncomingHttpHeaders }[] = [];
  readonly streams = new Set<ServerResponse>();
  /** Com isto ligado, os comandos ficam sem resposta até `release`. */
  hold = false;
  /** Aceita a conexão de eventos e não responde, como um app travado. */
  hangEvents = false;
  rejection: string | undefined;
  private held: (() => void)[] = [];
  private server: Server | undefined;
  private port = 0;

  get url(): string {
    return `http://127.0.0.1:${this.port}`;
  }

  countRequests(url: string): number {
    return this.requests.filter((request) => request.url === url).length;
  }

  async start(): Promise<void> {
    const server = createServer((request, response) => {
      const { url = "", headers } = request;
      this.requests.push({ url, headers });
      if (headers.host !== `127.0.0.1:${this.port}` || headers.origin !== undefined) {
        fail(response, 403, "pedido recusado");
      } else if (url === "/v1/devices") {
        reply(response, DEVICES);
      } else if (url === "/v1/applications") {
        reply(response, APPLICATIONS);
      } else if (url === "/v1/equalizer-presets") {
        reply(response, PRESETS);
      } else if (url === "/v1/events") {
        if (!this.hangEvents) this.openStream(response);
      } else if (url === "/v1/commands" && request.method === "POST") {
        let body = "";
        request.on("data", (chunk) => (body += chunk));
        request.on("end", () => this.accept(JSON.parse(body) as Command, response));
      } else {
        response.writeHead(404).end();
      }
    });
    this.server = server;
    // Uma volta do app reabre a mesma porta.
    await new Promise<void>((resolve) => server.listen(this.port, "127.0.0.1", resolve));
    this.port = (server.address() as AddressInfo).port;
  }

  async stop(): Promise<void> {
    const server = this.server;
    if (!server) return;
    this.server = undefined;
    this.streams.clear();
    const closed = new Promise((resolve) => server.close(resolve));
    server.closeAllConnections();
    await closed;
  }

  release(): void {
    this.hold = false;
    for (const respond of this.held.splice(0)) respond();
  }

  publish(change: (state: MixerState) => void): void {
    const before = JSON.stringify(this.state);
    change(this.state);
    // Como o serviço de verdade: um comando que não muda nada não gera evento.
    if (JSON.stringify(this.state) === before) return;
    for (const stream of this.streams) this.writeState(stream);
  }

  private openStream(response: ServerResponse): void {
    response.writeHead(200, { "Content-Type": "text/event-stream" });
    this.streams.add(response);
    response.on("close", () => this.streams.delete(response));
    this.writeState(response);
    // O keep-alive do axum, um comentário vazio.
    response.write(":\n\n");
  }

  private writeState(response: ServerResponse): void {
    response.write(`event: state\ndata: ${JSON.stringify(this.state)}\n\n`);
  }

  private accept(command: Command, response: ServerResponse): void {
    this.commands.push(command);
    const respond = () => {
      if (this.rejection) {
        fail(response, 422, this.rejection);
        return;
      }
      this.publish((state) => apply(state, command));
      reply(response, this.state);
    };
    if (this.hold) this.held.push(respond);
    else respond();
  }
}

function reply(response: ServerResponse, body: unknown, status = 200): void {
  response.writeHead(status, { "Content-Type": "application/json" }).end(JSON.stringify(body));
}

function fail(response: ServerResponse, status: number, error: string): void {
  reply(response, { error }, status);
}

function applyToApplication(state: MixerState, command: ApplicationCommand): void {
  const levels = (state.applicationLevels ??= {});
  const level = (levels[command.executable] ??= { volume: 1, muted: false });
  if (command.type === "toggleApplicationMuted") level.muted = !level.muted;
  if (command.type === "setApplicationVolume") level.volume = command.volume;
  if (command.type === "adjustApplicationVolume") {
    level.volume = Math.min(1, Math.max(0, level.volume + command.delta));
  }
}

function apply(state: MixerState, command: Command): void {
  if ("executable" in command) return applyToApplication(state, command);
  if (command.type === "setMicrophoneProcessing") {
    state.microphone = command.settings;
    return;
  }
  if (command.type === "setStreamerMode") {
    state.streamerMode = command.enabled;
    return;
  }
  if (command.type === "setLeveling") {
    state.channels.find(({ id }) => id === command.channel)!.leveling = command.strength;
    return;
  }
  if (command.type === "setSurround") {
    state.channels.find(({ id }) => id === command.channel)!.surround = command.enabled;
    return;
  }
  if (command.type === "setDevice") {
    state.devices[command.role] = command.device;
    return;
  }
  if (command.type === "applyEqualizerPreset" || command.type === "cycleEqualizerPreset") {
    const channel = state.channels.find(({ id }) => id === command.channel)!;
    const presets = "presets" in command ? command.presets : [command.preset];
    const next = (presets.indexOf(channel.equalizer?.preset ?? "") + 1) % presets.length;
    channel.equalizer = { preset: presets[next]! };
    return;
  }
  const levels =
    command.target === "master"
      ? state.master
      : state.channels.find(({ id }) => id === command.target)!.levels;
  const mixes = command.mix === "both" ? (["monitor", "stream"] as const) : [command.mix];
  const muted = mixes.some((mix) => !levels[mix].muted);
  for (const mix of mixes) {
    if (command.type === "setVolumeLocked") levels[mix].locked = command.locked;
    if (command.type === "setMuted") levels[mix].muted = command.muted;
    if (command.type === "toggleMuted") levels[mix].muted = muted;
    if (command.type === "setVolume") levels[mix].volume = command.volume;
    if (command.type === "adjustVolume") {
      levels[mix].volume = Math.min(1, Math.max(0, levels[mix].volume + command.delta));
    }
  }
}
