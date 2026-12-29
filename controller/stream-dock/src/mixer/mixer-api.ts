import { request, type IncomingMessage, type RequestOptions } from "node:http";
import type { AudioApplication, AudioDevice, Command, EqualizerPreset } from "./types";

export const DEFAULT_API_URL = "http://127.0.0.1:7417";
const REQUEST_TIMEOUT_MS = 3000;

/** O app respondeu, mas recusou o pedido. */
export class RejectedRequestError extends Error {}

/**
 * Pedidos à API local.
 *
 * Usa `node:http`, e não `fetch`: a API recusa pedidos com `Origin`, e o `fetch` do Node encerra
 * sozinho um fluxo de eventos que passe cinco minutos sem novidade.
 */
export class MixerApi {
  constructor(private readonly baseUrl: string = DEFAULT_API_URL) {}

  async getDevices(): Promise<AudioDevice[]> {
    return JSON.parse(await this.fetchText("/v1/devices")) as AudioDevice[];
  }

  async getApplications(): Promise<AudioApplication[]> {
    return JSON.parse(await this.fetchText("/v1/applications")) as AudioApplication[];
  }

  /** Os ajustes que vêm com o app. */
  async getEqualizerPresets(): Promise<EqualizerPreset[]> {
    return JSON.parse(await this.fetchText("/v1/equalizer-presets")) as EqualizerPreset[];
  }

  async sendCommand(command: Command): Promise<void> {
    await this.fetchText("/v1/commands", command);
  }

  /** Abre o fluxo de eventos. O tempo de espera é de quem chama, por meio de `signal`. */
  openEvents(signal: AbortSignal): Promise<IncomingMessage> {
    return this.open("/v1/events", { headers: { Accept: "text/event-stream" }, signal });
  }

  private async fetchText(path: string, body?: unknown): Promise<string> {
    const signal = AbortSignal.timeout(REQUEST_TIMEOUT_MS);
    const response = await this.open(path, { signal }, body);
    return readText(response);
  }

  private open(path: string, options: RequestOptions, body?: unknown): Promise<IncomingMessage> {
    const payload = body === undefined ? undefined : Buffer.from(JSON.stringify(body));
    const headers = payload
      ? { "Content-Type": "application/json", "Content-Length": payload.length }
      : options.headers;
    return new Promise((resolve, reject) => {
      const outgoing = request(new URL(path, this.baseUrl), {
        ...options,
        method: payload ? "POST" : "GET",
        headers,
      });
      outgoing.on("error", reject);
      outgoing.on("response", (response) => {
        if (response.statusCode === 200) return resolve(response);
        readText(response).then(
          (text) => reject(new RejectedRequestError(`${path}: ${response.statusCode} ${text}`)),
          reject,
        );
      });
      outgoing.end(payload);
    });
  }
}

async function readText(response: IncomingMessage): Promise<string> {
  response.setEncoding("utf8");
  let text = "";
  for await (const chunk of response) text += chunk;
  return text;
}
