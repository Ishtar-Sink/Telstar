import { describe, expect, it } from "vitest";
import { findAction } from "../src/actions";
import { channelLock } from "../src/actions/channel-lock";
import { equalizer } from "../src/actions/equalizer";
import { knobVolume } from "../src/actions/knob-volume";
import { inputDevice } from "../src/actions/input-device";
import { leveling } from "../src/actions/leveling";
import { microphoneProcessing } from "../src/actions/microphone-processing";
import { mute } from "../src/actions/mute";
import { outputDevice } from "../src/actions/output-device";
import { setVolume } from "../src/actions/set-volume";
import { streamerMode } from "../src/actions/streamer-mode";
import { surround } from "../src/actions/surround";
import { wrapTitle } from "../src/actions/wrap-title";
import { physicalDevices, shortDeviceName } from "../src/mixer/devices";
import { buildOptions } from "../src/inspector-options";
import { createSnapshot } from "./fixtures";

const mixer = createSnapshot();

describe("volume no botão", () => {
  it("mostra o nome e o volume da mixagem escolhida", () => {
    expect(knobVolume.render({}, mixer)).toEqual({ title: "Geral\n70%", state: 0 });
    expect(knobVolume.render({ target: "game", mix: "stream" }, mixer).title).toBe("Jogo\n40%");
    expect(knobVolume.render({ target: "game", mix: "both" }, mixer).title).toBe("Jogo\n70%");
  });

  it("mostra o mudo", () => {
    const muted = createSnapshot(({ master }) => (master.monitor.muted = true));
    expect(knobVolume.render({}, muted)).toEqual({ title: "Geral\nMudo", state: 1 });
  });

  it("converte giros em delta, com passo padrão, em texto e fora do limite", () => {
    const delta = (settings: object, ticks: number) =>
      knobVolume.rotate!({ target: "game", ...settings }, mixer, ticks);
    expect(delta({}, 3)).toEqual({ type: "adjustVolume", target: "game", mix: "monitor", delta: 0.06 });
    expect(delta({ step: "5", mix: "both" }, -1)).toMatchObject({ mix: "both", delta: -0.05 });
    expect(delta({ step: 900 }, 1)).toMatchObject({ delta: 1 });
    expect(delta({ step: "x" }, 1)).toMatchObject({ delta: 0.02 });
    expect(delta({}, 0)).toBeUndefined();
  });

  it("alterna o mudo ao apertar", () => {
    expect(knobVolume.press({}, mixer)).toEqual({
      type: "toggleMuted",
      target: "master",
      mix: "monitor",
    });
  });
});

describe("silenciar canal", () => {
  it("usa o ícone de microfone e distingue mudo parcial de total", () => {
    const live = { title: "Microfone", state: 0, image: "microphone" };
    expect(mute.render({ target: "mic" }, mixer)).toEqual(live);
    expect(mute.render({ target: "mic", mix: "both" }, mixer)).toEqual(live);
    const partial = createSnapshot(({ channels }) => (channels[0]!.levels.monitor.muted = true));
    expect(mute.render({ target: "game" }, partial)).toEqual({
      title: "Jogo\nMudo: Você",
      state: 0,
    });
    const muted = createSnapshot(({ channels }) => (channels[1]!.levels.stream.muted = true));
    expect(mute.render({ target: "mic", mix: "stream" }, muted)).toEqual({
      title: "Microfone\nMudo",
      state: 1,
      image: "microphone-muted",
    });
  });

  it("avisa quando o canal foi removido e não manda comando", () => {
    expect(mute.render({ target: "sumiu" }, mixer).title).toBe("Canal\nremovido");
    expect(mute.press({ target: "sumiu" }, mixer)).toBeUndefined();
  });
});

describe.each([mute, knobVolume])("mudo do microfone em $name", (action) => {
  const micMuted = (monitor: boolean, stream: boolean) =>
    createSnapshot(({ channels }) => {
      channels[1]!.levels.monitor.muted = monitor;
      channels[1]!.levels.stream.muted = stream;
    });

  it("sem mixagem escolhida, mexe só na Live", () => {
    const expected = { type: "toggleMuted", target: "mic", mix: "stream" };
    expect(action.press({ target: "mic" }, micMuted(true, false))).toEqual(expected);
    expect(action.press({ target: "mic" }, micMuted(true, true))).toEqual(expected);
  });

  it("em Ambas, silencia as duas e só devolve a Live", () => {
    const settings = { target: "mic", mix: "both" };
    const silence = { type: "setMuted", target: "mic", mix: "both", muted: true };
    const restore = { type: "setMuted", target: "mic", mix: "stream", muted: false };
    expect(action.press(settings, micMuted(true, false))).toEqual(silence);
    expect(action.press(settings, micMuted(false, false))).toEqual(silence);
    expect(action.press(settings, micMuted(true, true))).toEqual(restore);
    expect(action.press(settings, micMuted(false, true))).toEqual(restore);
  });

  it("obedece à escolha explícita do retorno", () => {
    const settings = { target: "mic", mix: "monitor" };
    expect(action.press(settings, mixer)).toEqual({ type: "toggleMuted", ...settings });
  });
});

it("o giro no microfone segue a mesma mixagem do mudo", () => {
  expect(knobVolume.rotate!({ target: "mic" }, mixer, 1)).toMatchObject({ mix: "stream" });
  expect(knobVolume.rotate!({ target: "sumiu" }, mixer, 1)).toBeUndefined();
});

describe("definir volume", () => {
  it("acende quando o canal já está no volume", () => {
    expect(setVolume.render({ target: "game", volume: 70 }, mixer)).toEqual({
      title: "Jogo\n70%",
      state: 1,
    });
    expect(setVolume.render({ target: "game", mix: "both", volume: 70 }, mixer).state).toBe(0);
  });

  it("aceita zero e manda o volume de 0 a 1", () => {
    expect(setVolume.press({ target: "game", volume: 0 }, mixer)).toMatchObject({ volume: 0 });
    expect(setVolume.press({ volume: "35" }, mixer)).toEqual({
      type: "setVolume",
      target: "master",
      mix: "monitor",
      volume: 0.35,
    });
  });
});

it("no canal bloqueado, o volume não muda e o mudo continua", () => {
  const locked = createSnapshot(({ channels }) => (channels[0]!.levels.monitor.locked = true));
  const settings = { target: "game" };
  expect(knobVolume.rotate!(settings, locked, 3)).toBeUndefined();
  expect(setVolume.press(settings, locked)).toBeUndefined();
  expect(knobVolume.press(settings, locked)).toMatchObject({ type: "toggleMuted" });
  for (const mix of ["stream", "both"]) {
    const command = { type: "adjustVolume", mix };
    expect(knobVolume.rotate!({ ...settings, mix }, locked, 3)).toMatchObject(command);
  }
});

describe("programas", () => {
  const spotify = { target: "app:spotify.exe" };
  const discord = { target: "app:discord.exe" };

  it("mostra o volume próprio, que é 100% quando ninguém mexeu", () => {
    expect(knobVolume.render(spotify, mixer)).toEqual({ title: "Spotify\n50%", state: 0 });
    expect(knobVolume.render(discord, mixer).title).toBe("Discord\n100%");
    expect(mute.render({ target: "app:game.exe" }, mixer).title).toBe("Meu jogo");
    expect(mute.render({ target: "app:system-sounds" }, mixer).title).toBe("Sons do s…");
    expect(setVolume.render({ ...spotify, volume: 50 }, mixer).state).toBe(1);
  });

  it("manda comandos de programa, sem mixagem", () => {
    const executable = "spotify.exe";
    expect(knobVolume.rotate!({ ...spotify, mix: "stream" }, mixer, -2)).toEqual({
      type: "adjustApplicationVolume",
      executable,
      delta: -0.04,
    });
    expect(mute.press(spotify, mixer)).toEqual({ type: "toggleApplicationMuted", executable });
    expect(setVolume.press({ ...spotify, volume: 30 }, mixer)).toEqual({
      type: "setApplicationVolume",
      executable,
      volume: 0.3,
    });
  });

  it("mostra o mudo e pede atualização num app antigo", () => {
    const muted = createSnapshot((state) => {
      state.applicationLevels = { "discord.exe": { volume: 1, muted: true } };
    });
    expect(mute.render(discord, muted)).toEqual({ title: "Discord\nMudo", state: 1 });
    const old = createSnapshot((state) => delete state.applicationLevels);
    expect(mute.render(discord, old).title).toBe("Atualize\no app");
    expect(mute.press(discord, old)).toBeUndefined();
    expect(buildOptions(old).applications).toEqual([]);
  });

  it("oferece os abertos e os que têm ajuste próprio, sem repetir", () => {
    expect(buildOptions(mixer).applications.map(({ name }) => name)).toEqual([
      "Discord",
      "Meu jogo",
      "Sons do sistema",
      "Spotify",
    ]);
  });
});

describe("nivelar e bloquear o volume", () => {
  const game = { target: "game" };

  it("liga o nivelador com a força da tecla e o desliga", () => {
    expect(leveling.render(game, mixer)).toEqual({ title: "Jogo\nDesligado", state: 0 });
    const command = { type: "setLeveling", channel: "game" };
    expect(leveling.press({ ...game, strength: 35 }, mixer)).toEqual({ ...command, strength: 0.35 });
    const on = createSnapshot(({ channels }) => (channels[0]!.leveling = 0.8));
    expect(leveling.render(game, on)).toEqual({ title: "Jogo\n80%", state: 1 });
    expect(leveling.press(game, on)).toEqual({ ...command, strength: 0 });
  });

  it("liga e desliga o surround e pede atualização num app antigo", () => {
    const command = { type: "setSurround", channel: "game" };
    expect(surround.render(game, mixer)).toEqual({ title: "Jogo\nEstéreo", state: 0 });
    expect(surround.press(game, mixer)).toEqual({ ...command, enabled: true });
    const on = createSnapshot(({ channels }) => (channels[0]!.surround = true));
    expect(surround.render(game, on)).toEqual({ title: "Jogo\nSurround", state: 1 });
    expect(surround.press(game, on)).toEqual({ ...command, enabled: false });
    const older = createSnapshot(({ channels }) => delete channels[0]!.surround);
    expect(surround.render(game, older).title).toBe("Atualize\no app");
    expect(surround.press(game, older)).toBeUndefined();
  });

  it("bloqueia e libera", () => {
    expect(channelLock.render(game, mixer)).toEqual({ title: "Jogo\nLivre", state: 0 });
    const locked = createSnapshot(({ channels }) => (channels[0]!.levels.stream.locked = true));
    const live = { ...game, mix: "stream" };
    expect(channelLock.render(live, locked)).toEqual({ title: "Jogo\nBloqueado", state: 1 });
    const command = { type: "setVolumeLocked", target: "game" };
    expect(channelLock.press(live, locked)).toEqual({ ...command, mix: "stream", locked: false });
    expect(channelLock.render(game, locked)).toEqual({ title: "Jogo\nLivre", state: 0 });
    expect(channelLock.press(game, locked)).toEqual({ ...command, mix: "both", locked: true });
    expect(channelLock.press({ target: "mic" }, mixer)).toMatchObject({ mix: "stream" });

    const older = createSnapshot(({ channels }) => delete channels[0]!.levels.monitor.locked);
    expect(channelLock.render(game, older).title).toBe("Atualize\no app");
    expect(channelLock.press(game, older)).toBeUndefined();
  });

  it("orienta quando falta algo e não manda comando", () => {
    const cases = [
      [{}, "Escolha\no canal"],
      [{ target: "sumiu" }, "Canal\nremovido"],
      [{ target: "mic" }, "Atualize\no app"],
    ] as const;
    for (const [settings, title] of cases) {
      expect(leveling.render(settings, mixer).title).toBe(title);
      expect(leveling.press(settings, mixer)).toBeUndefined();
    }
  });
});

describe("modo streamer", () => {
  const simple = createSnapshot((state) => (state.streamerMode = false));

  it("liga, desliga e pede atualização num app antigo", () => {
    const type = "setStreamerMode";
    expect(streamerMode.render({}, mixer)).toEqual({ title: "Streamer\nLigado", state: 1 });
    expect(streamerMode.press({}, mixer)).toEqual({ type, enabled: false });
    expect(streamerMode.render({}, simple)).toEqual({ title: "Streamer\nDesligado", state: 0 });
    expect(streamerMode.press({}, simple)).toEqual({ type, enabled: true });
    const older = createSnapshot((state) => delete state.streamerMode);
    expect(streamerMode.render({}, older).title).toBe("Atualize\no app");
    expect(streamerMode.press({}, older)).toBeUndefined();
  });

  it("desligado, Ambas controla o volume que resta", () => {
    const type = "toggleMuted";
    expect(mute.press({ target: "game" }, simple)).toEqual({ type, target: "game", mix: "monitor" });
    const microphone = { target: "mic", mix: "both" };
    expect(mute.press(microphone, simple)).toEqual({ type, target: "mic", mix: "stream" });
    const locked = createSnapshot((state) => {
      state.streamerMode = false;
      state.channels[1]!.levels.stream.locked = true;
    });
    expect(channelLock.render(microphone, locked).state).toBe(1);
  });

  it("desligado, a tecla de uma mixagem escondida avisa e não manda comando", () => {
    const hidden = [
      { target: "game", mix: "stream" },
      { target: "master", mix: "stream" },
      { target: "mic", mix: "monitor" },
    ];
    for (const settings of hidden) {
      for (const action of [mute, setVolume, knobVolume]) {
        expect(action.render(settings, simple).title).toBe("Só no modo\nstreamer");
        expect(action.press?.(settings, simple)).toBeUndefined();
      }
      expect(knobVolume.rotate!(settings, simple, 1)).toBeUndefined();
    }
    expect(channelLock.render(hidden[0]!, simple).title).toBe("Só no modo\nstreamer");
    expect(channelLock.press(hidden[0]!, simple)).toBeUndefined();
  });
});

describe("tratamento do microfone", () => {
  const { microphone } = mixer.state;
  const type = "setMicrophoneProcessing";

  it("liga e desliga a redução e o silêncio entre falas, sem mexer no resto", () => {
    expect(microphoneProcessing.render({}, mixer)).toEqual({ title: "Ruído\nReduzido", state: 1 });
    const settings = { ...microphone, noiseSuppression: false };
    expect(microphoneProcessing.press({}, mixer)).toEqual({ type, settings });
    expect(microphoneProcessing.press({ control: "gate" }, mixer)).toEqual({
      type,
      settings: { ...microphone, gateEnabled: true },
    });
  });

  it("alterna o tipo e, desligada, primeiro liga", () => {
    const control = { control: "model" };
    expect(microphoneProcessing.render(control, mixer).title).toBe("Redução\nLeve");
    expect(microphoneProcessing.press(control, mixer)).toEqual({
      type,
      settings: { ...microphone, suppressionModel: "advanced" },
    });
    const onGpu = createSnapshot((state) => (state.microphone.suppressionModel = "nvidia"));
    expect(microphoneProcessing.render(control, onGpu).title).toBe("Redução\nNVIDIA");
    expect(microphoneProcessing.press({ control: "model-nvidia" }, mixer)).toMatchObject({
      settings: { suppressionModel: "nvidia" },
    });
    expect(microphoneProcessing.press({ control: "model-nvidia" }, onGpu)).toMatchObject({
      settings: { suppressionModel: "light" },
    });
    const off = createSnapshot((state) => (state.microphone.noiseSuppression = false));
    expect(microphoneProcessing.render(control, off)).toMatchObject({ state: 0 });
    expect(microphoneProcessing.press(control, off)).toEqual({ type, settings: microphone });
  });
});

describe("trocar a saída", () => {
  const cycle = { mode: "cycle", device: "phones", alternateDevice: "speakers" };

  it("alterna entre duas e mostra a atual", () => {
    expect(outputDevice.press(cycle, mixer)).toEqual({
      type: "setDevice",
      role: "monitor",
      device: "speakers",
    });
    const onSpeakers = createSnapshot(({ devices }) => (devices.monitor = "speakers"));
    expect(outputDevice.press(cycle, onSpeakers)).toMatchObject({ device: "phones" });
    expect(outputDevice.render(cycle, onSpeakers)).toEqual({ title: "Caixas", state: 1 });
  });

  it("no modo fixo ignora a segunda saída", () => {
    const fixed = { ...cycle, mode: "fixed" };
    expect(outputDevice.press(fixed, mixer)).toMatchObject({ device: "phones" });
    expect(outputDevice.render({ ...fixed, device: "speakers" }, mixer).state).toBe(0);
  });

  it("orienta sem escolha e com o dispositivo ausente", () => {
    expect(outputDevice.render({}, mixer).title).toBe("Escolha\na saída");
    expect(outputDevice.press({}, mixer)).toBeUndefined();
    expect(outputDevice.render({ device: "sumiu" }, mixer).title).toBe("Saída\nausente");
  });

});

describe("trocar o microfone", () => {
  const cycle = { mode: "cycle", device: "usb-mic", alternateDevice: "headset-mic" };

  it("alterna entre dois e mostra o atual", () => {
    const next = { type: "setDevice", role: "microphone", device: "headset-mic" };
    expect(inputDevice.press(cycle, mixer)).toEqual(next);
    expect(inputDevice.render(cycle, mixer)).toEqual({ title: "fifine\nMicrophone", state: 1 });
    const onHeadset = createSnapshot(({ devices }) => (devices.microphone = "headset-mic"));
    expect(inputDevice.press(cycle, onHeadset)).toMatchObject({ device: "usb-mic" });
  });

  it("no modo fixo acende só quando é o microfone em uso", () => {
    const fixed = { device: "headset-mic" };
    expect(inputDevice.press(fixed, mixer)).toMatchObject({ device: "headset-mic" });
    expect(inputDevice.render(fixed, mixer)).toEqual({ title: "CORSAIR\nVIRTUOSO", state: 0 });
    expect(inputDevice.press({}, mixer)).toBeUndefined();
  });
});

describe("trocar o equalizador", () => {
  const cycle = { target: "game", mode: "cycle", presets: ["footsteps", "preset-1"] };

  it("no modo fixo mostra o ajuste da tecla e acende quando ele está em uso", () => {
    const fixed = { target: "game", preset: "footsteps", presets: ["flat"] };
    expect(equalizer.render(fixed, mixer)).toEqual({ title: "Jogo\nPassos", state: 0 });
    expect(equalizer.render({ ...fixed, preset: "flat" }, mixer).state).toBe(1);
    expect(equalizer.press(fixed, mixer)).toEqual({
      type: "applyEqualizerPreset",
      channel: "game",
      preset: "footsteps",
    });
  });

  it("alterna entre os marcados e mostra o que está valendo", () => {
    const { mode: _, ...command } = cycle;
    expect(equalizer.press(cycle, mixer)).toEqual({
      type: "cycleEqualizerPreset",
      channel: command.target,
      presets: command.presets,
    });
    expect(equalizer.render(cycle, mixer)).toEqual({ title: "Jogo\nPlano", state: 0 });
    const own = createSnapshot(({ channels }) => (channels[0]!.equalizer = { preset: "preset-1" }));
    expect(equalizer.render(cycle, own)).toEqual({ title: "Jogo\nMeu som", state: 1 });
    expect(equalizer.render({ ...cycle, target: "mic" }, mixer).title).toBe("Microfone\nPersonali…");
  });

  it("orienta quando falta algo e não manda comando", () => {
    const old = createSnapshot(({ channels }) => delete channels[0]!.equalizer);
    const cases = [
      [{}, mixer, "Escolha\no canal"],
      [{ target: "sumiu" }, mixer, "Canal\nremovido"],
      [{ target: "game" }, mixer, "Escolha\no ajuste"],
      [{ target: "game", mode: "cycle", presets: "x" }, mixer, "Escolha\no ajuste"],
      [cycle, old, "Atualize\no app"],
    ] as const;
    for (const [settings, snapshot, title] of cases) {
      expect(equalizer.render(settings, snapshot).title).toBe(title);
      expect(equalizer.press(settings, snapshot)).toBeUndefined();
    }
  });
});

describe("dispositivos oferecidos", () => {
  const ids = (snapshot: typeof mixer, direction: "output" | "input") =>
    physicalDevices(snapshot, direction).map(({ id }) => id);

  it("deixa de fora as duas pontas dos cabos em uso", () => {
    expect(ids(mixer, "output")).toEqual(["phones", "speakers"]);
    expect(ids(mixer, "input")).toEqual(["usb-mic", "headset-mic"]);
  });

  it("reconhece os cabos VB-Audio mesmo antes de o app usá-los", () => {
    const unassigned = createSnapshot(({ devices }) => {
      devices.sink = null;
      devices.stream = null;
    });
    expect(ids(unassigned, "output")).toEqual(["phones", "speakers"]);
    expect(ids(unassigned, "input")).toEqual(["usb-mic", "headset-mic"]);
  });

  it("usa o nome do aparelho no lugar do nome genérico do Windows", () => {
    expect(shortDeviceName("Alto-falantes (Logitech G560)")).toBe("Logitech G560");
    expect(shortDeviceName("LG ULTRAWIDE (NVIDIA High Definition Audio)")).toContain("LG ULTRAWIDE");
    expect(shortDeviceName("Caixas")).toBe("Caixas");
  });
});

it("quebra nomes longos em até duas linhas", () => {
  expect(wrapTitle("Fone de ouvido (Arctis)")).toBe("Fone de\nouvido");
  expect(wrapTitle("Altofalantesenormes")).toBe("Altofalan…");
});

it("acha a ação pelo UUID sem confundir nomes parecidos", () => {
  expect(findAction("qualquer.prefixo.set-volume")).toBe(setVolume);
  expect(findAction("qualquer.prefixo.outra")).toBeUndefined();
});
