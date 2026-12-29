import { describe, expect, it } from "vitest";
import { CommandQueue } from "../src/mixer/command-queue";
import type { Command, MixSelection } from "../src/mixer/types";

function setup() {
  const sent: Command[] = [];
  const pending: { resolve(): void; reject(error: Error): void }[] = [];
  const queue = new CommandQueue((command) => {
    sent.push(command);
    return new Promise((resolve, reject) => pending.push({ resolve, reject }));
  });
  const settle = async (error?: Error) => {
    const next = pending.shift()!;
    if (error) next.reject(error);
    else next.resolve();
    await new Promise((resolve) => setImmediate(resolve));
  };
  return { queue, sent, settle };
}

const adjust = (target: string, delta: number, mix: MixSelection = "monitor"): Command => ({
  type: "adjustVolume",
  target,
  mix,
  delta,
});
const toggle: Command = { type: "toggleMuted", target: "game", mix: "monitor" };
const fixed: Command = { type: "setVolume", target: "game", mix: "monitor", volume: 0.5 };

describe("CommandQueue", () => {
  it("envia o primeiro giro na hora e soma os que chegam durante o envio", async () => {
    const { queue, sent, settle } = setup();
    const all = [0.02, 0.02, 0.04, -0.02].map((delta) => queue.enqueue(adjust("game", delta)));
    expect(sent).toEqual([adjust("game", 0.02)]);
    await settle();
    expect(sent).toEqual([adjust("game", 0.02), adjust("game", 0.04)]);
    await settle();
    await Promise.all(all);
    expect(sent).toHaveLength(2);
  });

  it("não faz um alvo esperar pelo outro", () => {
    const { queue, sent } = setup();
    void queue.enqueue(adjust("game", 0.02));
    void queue.enqueue(adjust("master", 0.02));
    expect(sent).toHaveLength(2);
  });

  it("não mistura mixagens e soma mesmo com um mudo no meio", async () => {
    const { queue, sent, settle } = setup();
    void queue.enqueue(adjust("game", 0.01));
    void queue.enqueue(adjust("game", 0.02));
    void queue.enqueue(adjust("game", 0.05, "stream"));
    void queue.enqueue(toggle);
    void queue.enqueue(adjust("game", 0.02));
    for (let i = 0; i < 4; i++) await settle();
    expect(sent.slice(1)).toEqual([adjust("game", 0.04), adjust("game", 0.05, "stream"), toggle]);
  });

  it("não soma através de um volume fixo", async () => {
    const { queue, sent, settle } = setup();
    for (const command of [toggle, adjust("game", 0.02), fixed, adjust("game", 0.04)]) {
      void queue.enqueue(command);
    }
    for (let i = 0; i < 4; i++) await settle();
    expect(sent).toEqual([toggle, adjust("game", 0.02), fixed, adjust("game", 0.04)]);
  });

  it("soma os giros de cada programa à parte", async () => {
    const { queue, sent, settle } = setup();
    const turn = (executable: string, delta: number): Command => ({
      type: "adjustApplicationVolume",
      executable,
      delta,
    });
    for (const delta of [0.02, 0.02, 0.04]) void queue.enqueue(turn("spotify.exe", delta));
    void queue.enqueue(turn("discord.exe", 0.02));
    await settle();
    expect(sent.slice(1)).toEqual([turn("discord.exe", 0.02), turn("spotify.exe", 0.06)]);
  });

  it("não envia giros que se anulam", async () => {
    const { queue, sent, settle } = setup();
    void queue.enqueue(toggle);
    void queue.enqueue(adjust("game", 0.02));
    const last = queue.enqueue(adjust("game", -0.02));
    await settle();
    await last;
    expect(sent).toEqual([toggle]);
  });

  it("descarta o que esperava quando um envio falha e volta a funcionar", async () => {
    const { queue, sent, settle } = setup();
    const results = Promise.allSettled([
      queue.enqueue(adjust("game", 0.02)),
      queue.enqueue(adjust("game", 0.02)),
      queue.enqueue(toggle),
    ]);
    await settle(new Error("sem conexão"));
    expect((await results).map(({ status }) => status)).toEqual(["rejected", "rejected", "rejected"]);
    void queue.enqueue(toggle);
    expect(sent).toEqual([adjust("game", 0.02), toggle]);
  });
});
