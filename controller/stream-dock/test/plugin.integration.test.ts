import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { WebSocketServer, type WebSocket } from "ws";
import type { HostCommand } from "../src/host/host-connection";
import type { OptionsMessage } from "../src/inspector-protocol";
import { PLUGIN_UUID } from "../src/product";
import { FakeMixer } from "./fake-mixer";
import { waitUntil } from "./fixtures";

const BUILT_PLUGIN = join(import.meta.dirname, `../dist/${PLUGIN_UUID}.sdPlugin`);

let mixer: FakeMixer;
let host: WebSocketServer;
let socket: WebSocket;
let plugin: ChildProcess;
let folder: string;
let received: HostCommand[];

const uuid = (action: string) => `${PLUGIN_UUID}.${action}`;
const emit = (event: string, action: string, context: string, payload: object = {}) =>
  socket.send(JSON.stringify({ event, action: uuid(action), context, payload }));

function last<T>(event: HostCommand["event"], context: string, field: string): T | undefined {
  const command = received.findLast((it) => it.event === event && it.context === context);
  return (command?.payload as Record<string, T> | undefined)?.[field];
}
const title = (context: string) => last<string>("setTitle", context, "title");
const state = (context: string) => last<number>("setState", context, "state");
const image = (context: string) => last<string>("setImage", context, "image");

beforeEach(async () => {
  received = [];
  mixer = new FakeMixer();
  await mixer.start();
  host = new WebSocketServer({ port: 0, host: "127.0.0.1" });
  await once(host, "listening");
  // Uma cópia, porque o plugin grava o registro dentro da própria pasta.
  folder = mkdtempSync(join(tmpdir(), "stream-dock-"));
  cpSync(BUILT_PLUGIN, folder, { recursive: true });

  const connected = once(host, "connection");
  const info = JSON.stringify({ application: { language: "pt", version: "6.4" } });
  plugin = spawn(
    process.execPath,
    [
      join(folder, "bin/plugin.js"),
      ...["-port", String((host.address() as AddressInfo).port)],
      ...["-pluginUUID", "plugin-1", "-registerEvent", "registerPlugin", "-info", info],
    ],
    { env: { ...process.env, MIXER_API_URL: mixer.url }, stdio: "inherit" },
  );
  [socket] = (await connected) as [WebSocket];
  const [registration] = await once(socket, "message");
  expect(JSON.parse(String(registration))).toEqual({ event: "registerPlugin", uuid: "plugin-1" });
  socket.on("message", (data) => received.push(JSON.parse(String(data)) as HostCommand));
});

afterEach(async () => {
  plugin.kill();
  host.close();
  await mixer.stop();
  rmSync(folder, { recursive: true, force: true });
});

it("soma giros rápidos num pedido por vez e segue o estado vivo", async () => {
  const settings = { target: "game", step: "2" };
  emit("willAppear", "knob-volume", "knob", { settings });
  await waitUntil(() => title("knob") === "Jogo\n70%");

  mixer.hold = true;
  emit("dialRotate", "knob-volume", "knob", { settings, ticks: -1, pressed: false });
  await waitUntil(() => mixer.commands.length === 1);
  for (let i = 0; i < 10; i++) emit("dialRotate", "knob-volume", "knob", { settings, ticks: -1 });
  await new Promise((resolve) => setTimeout(resolve, 100));
  expect(mixer.commands).toHaveLength(1);
  mixer.release();
  await waitUntil(() => title("knob") === "Jogo\n48%");
  expect(mixer.commands.map((command) => "delta" in command && command.delta)).toEqual([-0.02, -0.2]);

  emit("dialDown", "knob-volume", "knob", { settings });
  await waitUntil(() => title("knob") === "Jogo\nMudo" && state("knob") === 1);
  expect(mixer.requests.every(({ headers }) => headers.origin === undefined)).toBe(true);
});

it("atende as teclas de mudo, volume fixo e saída", async () => {
  const cycle = { mode: "cycle", device: "phones", alternateDevice: "speakers" };
  emit("willAppear", "mute", "mic", { settings: { target: "mic", mix: "stream" } });
  emit("willAppear", "set-volume", "fixed", { settings: { target: "game", volume: 25 } });
  emit("willAppear", "output-device", "output", { settings: cycle });
  await waitUntil(() => title("output") === "Arctis\nNova");
  expect(image("mic")).toMatch(/^data:image\/png;base64,/);

  emit("keyDown", "mute", "mic", { settings: { target: "mic", mix: "stream" } });
  emit("keyDown", "set-volume", "fixed", { settings: { target: "game", volume: 25 } });
  emit("keyDown", "output-device", "output", { settings: cycle });
  await waitUntil(() => state("mic") === 1 && state("fixed") === 1 && title("output") === "Caixas");

  emit("didReceiveSettings", "set-volume", "fixed", { settings: { target: "game", volume: 60 } });
  await waitUntil(() => title("fixed") === "Jogo\n60%" && state("fixed") === 0);
});

it("roda os ajustes do equalizador de um canal", async () => {
  const settings = { target: "game", mode: "cycle", presets: ["footsteps", "preset-1"] };
  emit("willAppear", "equalizer", "eq", { settings });
  await waitUntil(() => title("eq") === "Jogo\nPlano");
  for (const name of ["Passos", "Meu som", "Passos"]) {
    emit("keyDown", "equalizer", "eq", { settings });
    await waitUntil(() => title("eq") === `Jogo\n${name}` && state("eq") === 1);
  }
});

it("controla um programa, o nivelador, o surround, o bloqueio e a redução de ruído", async () => {
  const program = { target: "app:discord.exe" };
  const channel = { target: "game" };
  emit("willAppear", "knob-volume", "app", { settings: program });
  await waitUntil(() => title("app") === "Discord\n100%");
  emit("dialRotate", "knob-volume", "app", { settings: program, ticks: -5 });
  await waitUntil(() => title("app") === "Discord\n90%");
  emit("dialDown", "knob-volume", "app", { settings: program });
  await waitUntil(() => title("app") === "Discord\nMudo" && state("app") === 1);

  for (const [action, settings, expected] of [
    ["leveling", channel, "Jogo\n60%"],
    ["surround", channel, "Jogo\nSurround"],
    ["channel-lock", channel, "Jogo\nBloqueado"],
    ["microphone-processing", {}, "Ruído\nOriginal"],
  ] as const) {
    emit("willAppear", action, action, { settings });
    emit("keyDown", action, action, { settings });
    await waitUntil(() => title(action) === expected);
  }
});

it("nunca liga o retorno do microfone em Ambas e troca o microfone", async () => {
  const settings = { target: "mic", mix: "both" };
  const mic = () => mixer.state.channels[1]!.levels;
  emit("willAppear", "mute", "mic", { settings });
  emit("willAppear", "input-device", "input", { settings: { device: "headset-mic" } });
  await waitUntil(() => title("mic") === "Microfone" && title("input") === "CORSAIR\nVIRTUOSO");

  emit("keyDown", "mute", "mic", { settings });
  await waitUntil(() => state("mic") === 1);
  expect([mic().monitor.muted, mic().stream.muted]).toEqual([true, true]);
  emit("keyDown", "mute", "mic", { settings });
  await waitUntil(() => state("mic") === 0);
  expect([mic().monitor.muted, mic().stream.muted]).toEqual([true, false]);

  emit("keyDown", "input-device", "input", { settings: { device: "headset-mic" } });
  await waitUntil(() => state("input") === 1);
  expect(mixer.state.devices).toMatchObject({ microphone: "headset-mic", monitor: "phones" });
});

it("mostra o app fechado sem inundar o host e se recupera sozinho", async () => {
  emit("willAppear", "mute", "key", { settings: { target: "game" } });
  await waitUntil(() => title("key") === "Jogo");
  await mixer.stop();
  await waitUntil(() => title("key") === "App\nfechado");
  expect(image("key")).toMatch(/^data:image\/png;base64,/);

  const before = received.length;
  for (let i = 0; i < 20; i++) emit("dialRotate", "knob-volume", "knob", { settings: {}, ticks: 1 });
  emit("keyDown", "mute", "key", { settings: { target: "game" } });
  await new Promise((resolve) => setTimeout(resolve, 1200));
  expect(received.slice(before)).toEqual([{ event: "showAlert", context: "key" }]);

  await mixer.start();
  await waitUntil(() => title("key") === "Jogo" && image("key") === "");
  expect(mixer.commands).toEqual([]);
  const log = readFileSync(join(folder, "logs/plugin.log"), "utf8");
  expect(log.trim().split("\n").length).toBeLessThan(8);
});

it("entrega ao inspetor os canais e as saídas e avisa quando o app fecha", async () => {
  const options = () =>
    received.findLast(({ event }) => event === "sendToPropertyInspector")?.payload as
      | OptionsMessage
      | undefined;
  emit("sendToPlugin", "output-device", "key", { event: "getOptions" });
  await waitUntil(() => options()?.outputs.length === 2);
  expect(options()!.inputs.map(({ id }) => id)).toEqual(["usb-mic", "headset-mic"]);
  expect(options()!.targets.map(({ name }) => name)).toEqual(["Geral", "Jogo", "Microfone"]);
  await mixer.stop();
  await waitUntil(() => options()!.notice !== "");
});

it("encerra quando o Stream Dock fecha", async () => {
  const exited = once(plugin, "exit");
  socket.close();
  expect((await exited)[0]).toBe(0);
});

it("o manifesto só aponta para arquivos que existem", () => {
  const manifest = JSON.parse(readFileSync(join(BUILT_PLUGIN, "manifest.json"), "utf8"));
  const images = [manifest.Icon, manifest.CategoryIcon];
  for (const action of manifest.Actions) {
    expect(action.UUID.startsWith(`${manifest.UUID}.`)).toBe(true);
    expect(existsSync(join(BUILT_PLUGIN, action.PropertyInspectorPath))).toBe(true);
    images.push(action.Icon, ...action.States.map(({ Image }: { Image: string }) => Image));
  }
  for (const path of images) expect(existsSync(join(BUILT_PLUGIN, `${path}.png`))).toBe(true);
  expect(existsSync(join(BUILT_PLUGIN, manifest.CodePath))).toBe(true);
});
