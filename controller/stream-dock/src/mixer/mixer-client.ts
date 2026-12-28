import type { Logger } from "../logger";
import { CommandQueue } from "./command-queue";
import { RejectedRequestError, type MixerApi } from "./mixer-api";
import { StateStream } from "./state-stream";
import type { AudioDevice, Command, MixerState } from "./types";

/** O que o plugin sabe do mixer enquanto ele está no ar. */
export interface MixerSnapshot {
  state: MixerState;
  devices: AudioDevice[];
}

/** Fachada do mixer: o estado vivo, que só vem do fluxo de eventos, e o envio de comandos. */
export class MixerClient {
  private state: MixerState | undefined;
  private devices: AudioDevice[] = [];
  private readonly stream: StateStream;
  private readonly queue: CommandQueue;

  constructor(
    private readonly api: MixerApi,
    private readonly logger: Logger,
    private readonly onChange: () => void,
  ) {
    this.stream = new StateStream(
      api,
      { onState: (state) => this.acceptState(state), onDisconnected: () => this.disconnect() },
      logger,
    );
    this.queue = new CommandQueue((command) => this.send(command));
  }

  /** `undefined` enquanto o app está fechado. */
  get snapshot(): MixerSnapshot | undefined {
    return this.state && { state: this.state, devices: this.devices };
  }

  start(): void {
    this.stream.start();
  }

  stop(): void {
    this.stream.stop();
  }

  execute(command: Command): Promise<void> {
    return this.queue.enqueue(command);
  }

  async refreshDevices(): Promise<void> {
    try {
      this.devices = await this.api.getDevices();
      this.onChange();
    } catch (error) {
      this.logger.error(`Falha ao listar os dispositivos: ${error}`);
    }
  }

  private async send(command: Command): Promise<void> {
    if (!this.state) throw new Error("o app está fechado");
    try {
      await this.api.sendCommand(command);
    } catch (error) {
      if (!(error instanceof RejectedRequestError)) this.stream.reconnect();
      throw error;
    }
  }

  private acceptState(state: MixerState): void {
    const previous = this.state?.devices;
    const deviceChanged =
      previous?.monitor !== state.devices.monitor ||
      previous?.microphone !== state.devices.microphone;
    const connected = !this.state;
    this.state = state;
    this.onChange();
    // A lista de dispositivos não vem nos eventos; estes são os momentos em que ela importa.
    if (connected || deviceChanged) void this.refreshDevices();
  }

  private disconnect(): void {
    if (!this.state) return;
    this.state = undefined;
    this.onChange();
  }
}
