import type { Logger } from "../logger";
import { CommandQueue } from "./command-queue";
import { RejectedRequestError, type MixerApi } from "./mixer-api";
import { StateStream } from "./state-stream";
import type {
  AudioApplication,
  AudioDevice,
  Command,
  EqualizerPreset,
  MixerState,
} from "./types";

/** O que o plugin sabe do mixer enquanto ele está no ar. */
export interface MixerSnapshot {
  state: MixerState;
  devices: AudioDevice[];
  /** Os programas abertos na última consulta. */
  applications: AudioApplication[];
  /** Os ajustes de equalizador prontos e os do usuário. */
  presets: EqualizerPreset[];
}

/** Fachada do mixer: o estado vivo, que só vem do fluxo de eventos, e o envio de comandos. */
export class MixerClient {
  private state: MixerState | undefined;
  private devices: AudioDevice[] = [];
  private applications: AudioApplication[] = [];
  private builtInPresets: EqualizerPreset[] = [];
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
    if (!this.state) return undefined;
    const presets = [...this.builtInPresets, ...(this.state.equalizerPresets ?? [])];
    return {
      state: this.state,
      devices: this.devices,
      applications: this.applications,
      presets,
    };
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

  async refreshApplications(): Promise<void> {
    // Um app anterior à 0.6.0 não tem esta lista.
    if (!this.state?.applicationLevels) return;
    try {
      this.applications = await this.api.getApplications();
      this.onChange();
    } catch (error) {
      this.logger.error(`Falha ao listar os programas: ${error}`);
    }
  }

  private async loadPresets(): Promise<void> {
    try {
      this.builtInPresets = await this.api.getEqualizerPresets();
      this.onChange();
    } catch (error) {
      this.logger.error(`Falha ao listar os ajustes do equalizador: ${error}`);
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
    if (connected) {
      void this.loadPresets();
      void this.refreshApplications();
    }
    if (connected || deviceChanged) void this.refreshDevices();
  }

  private disconnect(): void {
    if (!this.state) return;
    this.state = undefined;
    this.onChange();
  }
}
