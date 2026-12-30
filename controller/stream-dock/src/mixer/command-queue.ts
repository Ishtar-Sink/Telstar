import type { Command, MixSelection } from "./types";

type Send = (command: Command) => Promise<void>;

interface Entry {
  command: Command;
  settle: { resolve(): void; reject(error: unknown): void }[];
}

/**
 * Envia um comando por vez para cada alvo.
 *
 * Os giros que chegam durante um envio viram um só, com a soma dos deltas: o botão pode girar
 * rápido sem acumular pedidos nem perder curso.
 */
export class CommandQueue {
  private readonly waiting = new Map<string, Entry[]>();

  constructor(private readonly send: Send) {}

  enqueue(command: Command): Promise<void> {
    return new Promise((resolve, reject) => {
      const settle = { resolve, reject };
      const key = targetKey(command);
      const entries = this.waiting.get(key);
      if (!entries) {
        const first = [{ command, settle: [settle] }];
        this.waiting.set(key, first);
        void this.drain(key, first);
        return;
      }
      const merged = findMergeable(entries, command);
      if (merged) {
        merged.command = sumDeltas(merged.command, command);
        merged.settle.push(settle);
      } else {
        entries.push({ command, settle: [settle] });
      }
    });
  }

  private async drain(key: string, entries: Entry[]): Promise<void> {
    for (let entry = entries.shift(); entry; entry = entries.shift()) {
      try {
        if (!isNoop(entry.command)) await this.send(entry.command);
        for (const { resolve } of entry.settle) resolve();
      } catch (error) {
        // O que esperava foi pedido sobre um estado que não se confirmou: aplicá-lo depois,
        // com o app já de volta, mudaria o som sem ninguém tocar no controle.
        const dropped = [entry, ...entries.splice(0)];
        for (const { reject } of dropped.flatMap((item) => item.settle)) reject(error);
      }
    }
    this.waiting.delete(key);
  }
}

function targetKey(command: Command): string {
  if (command.type === "setDevice") return `device:${command.role}`;
  if (command.type === "setMicrophoneProcessing") return "microphone";
  if (command.type === "setStreamerMode") return "streamer-mode";
  if ("executable" in command) return `application:${command.executable}`;
  if ("channel" in command) return `sound:${command.channel}`;
  return `level:${"id" in command ? command.id : command.target}`;
}

type Turn = Extract<Command, { delta: number }>;

export function isTurn(command: Command): command is Turn {
  return "delta" in command;
}

function mixOf(command: Command): MixSelection | undefined {
  return "mix" in command ? command.mix : undefined;
}

function findMergeable(entries: Entry[], command: Command): Entry | undefined {
  if (!isTurn(command)) return undefined;
  // Somar através de um volume fixo mudaria o resultado; através de um mudo, não.
  for (const entry of [...entries].reverse()) {
    if ("volume" in entry.command) return undefined;
    if (isTurn(entry.command) && mixOf(entry.command) === mixOf(command)) return entry;
  }
  return undefined;
}

function sumDeltas(current: Command, added: Command): Command {
  if (!isTurn(current) || !isTurn(added)) return current;
  return { ...current, delta: roundDelta(current.delta + added.delta) };
}

function roundDelta(delta: number): number {
  return Math.round(delta * 1e4) / 1e4;
}

function isNoop(command: Command): boolean {
  return isTurn(command) && command.delta === 0;
}
