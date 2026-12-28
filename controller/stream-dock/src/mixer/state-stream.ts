import type { Logger } from "../logger";
import type { MixerApi } from "./mixer-api";
import { SseParser } from "./sse-parser";
import type { MixerState } from "./types";

const FIRST_RETRY_MS = 500;
const MAX_RETRY_MS = 5000;
const FIRST_STATE_TIMEOUT_MS = 3000;

export interface StateStreamListener {
  onState(state: MixerState): void;
  onDisconnected(): void;
}

export function retryDelay(failures: number): number {
  return Math.min(MAX_RETRY_MS, FIRST_RETRY_MS * 2 ** Math.max(0, failures - 1));
}

/** Mantém aberto o fluxo de eventos do mixer e reconecta com espera crescente. */
export class StateStream {
  private failures = 0;
  private lastFailure = "";
  private attempt: AbortController | undefined;
  private retryTimer: NodeJS.Timeout | undefined;

  constructor(
    private readonly api: MixerApi,
    private readonly listener: StateStreamListener,
    private readonly logger: Logger,
  ) {}

  start(): void {
    void this.run();
  }

  stop(): void {
    clearTimeout(this.retryTimer);
    const attempt = this.attempt;
    this.attempt = undefined;
    attempt?.abort();
  }

  /** Derruba a conexão atual, para quando se descobre por outro caminho que o app não responde. */
  reconnect(): void {
    this.attempt?.abort();
  }

  private async run(): Promise<void> {
    const attempt = new AbortController();
    this.attempt = attempt;
    let reason = "conexão encerrada pelo app";
    try {
      await this.read(attempt);
    } catch (error) {
      reason = String(error);
    }
    if (this.attempt !== attempt) return;
    attempt.abort();
    this.scheduleRetry(reason);
  }

  private async read(attempt: AbortController): Promise<void> {
    // Um app travado aceita a conexão e não responde: sem este limite, a espera seria eterna.
    const timeout = setTimeout(() => attempt.abort(), FIRST_STATE_TIMEOUT_MS);
    try {
      const response = await this.api.openEvents(attempt.signal);
      response.setEncoding("utf8");
      const parser = new SseParser();
      for await (const chunk of response) {
        for (const { event, data } of parser.push(chunk as string)) {
          if (event !== "state") continue;
          const state = JSON.parse(data) as MixerState;
          clearTimeout(timeout);
          this.markConnected();
          this.listener.onState(state);
        }
      }
    } finally {
      clearTimeout(timeout);
    }
  }

  private markConnected(): void {
    if (this.lastFailure || this.failures > 0) this.logger.info("Conectado ao mixer");
    this.failures = 0;
    this.lastFailure = "";
  }

  private scheduleRetry(reason: string): void {
    this.failures += 1;
    // O app pode passar horas fechado: registra cada motivo uma vez, não cada tentativa.
    if (reason !== this.lastFailure) this.logger.info(`Mixer fora do ar: ${reason}`);
    this.lastFailure = reason;
    this.listener.onDisconnected();
    this.retryTimer = setTimeout(() => void this.run(), retryDelay(this.failures));
  }
}
