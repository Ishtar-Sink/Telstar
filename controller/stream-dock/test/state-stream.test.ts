import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { MixerApi } from "../src/mixer/mixer-api";
import { MixerClient } from "../src/mixer/mixer-client";
import { retryDelay } from "../src/mixer/state-stream";
import { FakeMixer } from "./fake-mixer";
import { silentLogger, waitUntil } from "./fixtures";

describe("conexão com o mixer", () => {
  let server: FakeMixer;
  let client: MixerClient;
  const online = () => client.snapshot !== undefined;

  beforeEach(async () => {
    server = new FakeMixer();
    await server.start();
    client = new MixerClient(new MixerApi(server.url), silentLogger, () => {});
  });
  afterEach(async () => {
    client.stop();
    await server.stop();
  });

  it("acompanha o estado só pelos eventos, sem consultas repetidas", async () => {
    client.start();
    await waitUntil(() => client.snapshot?.devices.length === 9);
    server.publish((state) => (state.master.monitor.volume = 0.3));
    await waitUntil(() => client.snapshot?.state.master.monitor.volume === 0.3);
    await new Promise((resolve) => setTimeout(resolve, 700));
    // As três listas são pedidas juntas e podem chegar em qualquer ordem.
    expect(server.requests.map(({ url }) => url).sort()).toEqual([
      "/v1/applications",
      "/v1/devices",
      "/v1/equalizer-presets",
      "/v1/events",
    ]);
  });

  it("reconecta quando o app cai e volta", async () => {
    client.start();
    await waitUntil(online);
    await server.stop();
    await waitUntil(() => !online());
    await expect(
      client.execute({ type: "toggleMuted", target: "game", mix: "both" }),
    ).rejects.toThrow("fechado");
    await server.start();
    await waitUntil(online);
    expect(server.commands).toEqual([]);
  });

  it("desiste de um app travado e tenta de novo", async () => {
    server.hangEvents = true;
    client.start();
    await waitUntil(() => server.countRequests("/v1/events") === 1);
    server.hangEvents = false;
    await waitUntil(online, 6000);
    expect(server.countRequests("/v1/events")).toBe(2);
  });

  it("uma recusa de regra não derruba a conexão", async () => {
    client.start();
    await waitUntil(online);
    server.rejection = "canal desconhecido: x";
    await expect(
      client.execute({ type: "toggleMuted", target: "game", mix: "both" }),
    ).rejects.toThrow("canal desconhecido");
    expect(online()).toBe(true);
  });
});

it("a espera cresce até o teto", () => {
  expect([1, 2, 3, 4, 5, 50].map(retryDelay)).toEqual([500, 1000, 2000, 4000, 5000, 5000]);
});
