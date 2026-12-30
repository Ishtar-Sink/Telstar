import { readFileSync } from "node:fs";
import { join } from "node:path";
import { JSDOM } from "jsdom";
import { expect, it } from "vitest";
import { SettingsForm } from "../src/inspector/form";
import type { OptionsMessage } from "../src/inspector-protocol";
import type { RawSettings } from "../src/settings";

const OPTIONS: OptionsMessage = {
  event: "options",
  notice: "",
  targets: [
    { id: "master", name: "Geral", isMicrophone: false },
    { id: "game", name: "Jogo <b>", isMicrophone: false },
    { id: "mic", name: "Microfone", isMicrophone: true },
  ],
  applications: [{ id: "app:discord.exe", name: "Discord" }],
  channels: [{ id: "game", name: "Jogo" }],
  applicationChannels: [{ id: "game", name: "Jogo" }],
  presets: [
    { id: "flat", name: "Plano" },
    { id: "footsteps", name: "Passos" },
  ],
  outputs: [{ id: "phones", name: "Fone" }],
  inputs: [{ id: "usb-mic", name: "Microfone USB" }],
};

function open(page: string) {
  const html = readFileSync(join(import.meta.dirname, `../assets/ui/${page}.html`), "utf8");
  const { window } = new JSDOM(html);
  const { document } = window;
  const saved: RawSettings[] = [];
  const form = new SettingsForm(document, (settings) => saved.push(settings));
  const field = (name: string) =>
    document.querySelector<HTMLSelectElement>(`[data-setting="${name}"]`)!;
  const change = (name: string, value: string) => {
    field(name).value = value;
    field(name).dispatchEvent(new window.Event("change", { bubbles: true }));
  };
  return { document, form, field, change, saved };
}

it("mostra os valores de fábrica e grava só o que mudou", () => {
  const { form, field, change, saved } = open("knob-volume");
  form.showSettings({});
  form.showOptions(OPTIONS);
  expect([field("target").value, field("mix").value, field("step").value]).toEqual([
    "master",
    "monitor",
    "2",
  ]);
  change("target", "game");
  change("step", "5");
  expect(saved).toEqual([{ target: "game" }, { target: "game", step: 5 }]);
  expect(field("target").selectedOptions[0]!.textContent).toBe("Jogo <b>");
});

it("não grava passo inválido", () => {
  const { form, change, saved } = open("knob-volume");
  form.showSettings({});
  change("step", "0");
  change("step", "");
  expect(saved).toEqual([]);
});

it("mantém visível a escolha salva quando o app está fechado", () => {
  const { document, form, field } = open("mute");
  form.showSettings({ target: "media" });
  form.showOptions({ ...OPTIONS, notice: "App fechado" });
  expect(field("target").value).toBe("media");
  expect(document.getElementById("notice")!.hidden).toBe(false);
});

it("só mostra a segunda saída ao alternar", () => {
  const { form, field, change } = open("output-device");
  form.showSettings({});
  form.showOptions(OPTIONS);
  const row = field("alternateDevice").closest("label")!;
  expect(row.hidden).toBe(true);
  change("mode", "cycle");
  expect(row.hidden).toBe(false);
});

it("sugere Live ao escolher o microfone, sem trocar uma mixagem já escolhida", () => {
  const { form, field, change, saved } = open("mute");
  form.showSettings({});
  form.showOptions(OPTIONS);
  expect(field("mix").value).toBe("both");
  change("target", "mic");
  expect(field("mix").value).toBe("stream");
  expect(saved).toEqual([{ target: "mic" }]);

  form.showSettings({ target: "mic", mix: "both" });
  expect(field("mix").value).toBe("both");
});

it("lista os microfones na ação de trocar o microfone", () => {
  const { form, field } = open("input-device");
  form.showSettings({ device: "usb-mic" });
  form.showOptions(OPTIONS);
  expect([...field("device").options].map(({ value }) => value)).toEqual(["", "usb-mic"]);
});

it("marca vários ajustes do equalizador e mantém o que não está na lista", () => {
  const { document, form, field, change, saved } = open("equalizer");
  form.showSettings({ target: "game", presets: ["apagado"] });
  form.showOptions(OPTIONS);
  const boxes = () => [...document.querySelectorAll<HTMLInputElement>("[data-choices] input")];
  expect(field("preset").closest("label")!.hidden).toBe(false);
  change("mode", "cycle");
  expect(field("preset").closest("label")!.hidden).toBe(true);
  expect(boxes().map(({ value, checked }) => [value, checked])).toEqual([
    ["flat", false],
    ["footsteps", false],
    ["apagado", true],
  ]);
  for (const index of [1, 0, 2]) boxes()[index]!.click();
  expect(saved.at(-1)).toEqual({ target: "game", mode: "cycle", presets: ["flat", "footsteps"] });
});

it("oferece os programas à parte e esconde a mixagem, que não vale para eles", () => {
  const { document, form, field, change, saved } = open("knob-volume");
  form.showSettings({ target: "app:chrome.exe" });
  form.showOptions(OPTIONS);
  const mix = field("mix").closest("label")!;
  expect(field("target").selectedOptions[0]!.textContent).toBe("Chrome (fechado)");
  expect(mix.hidden).toBe(true);
  expect(document.querySelector("optgroup")!.label).toBe("Programas");

  change("target", "app:discord.exe");
  expect(saved).toEqual([{ target: "app:discord.exe" }]);
  change("target", "game");
  expect(mix.hidden).toBe(false);
});

it.each(["leveling", "surround", "channel-lock", "microphone-processing"])("abre a configuração de %s", (page) => {
  const { form, field } = open(page);
  form.showSettings({});
  form.showOptions(OPTIONS);
  const name = page === "microphone-processing" ? "control" : "target";
  expect(field(name).value).toBe(name === "control" ? "suppression" : "");
});
