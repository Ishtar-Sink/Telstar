const KEY_TITLE = { ShowTitle: true, TitleAlignment: "bottom", FontSize: "12" };

function action(product, { name, label, tooltip, controller, images }) {
  return {
    Name: label,
    UUID: `${product.uuid}.${name}`,
    Icon: `images/action-${name}`,
    Tooltip: tooltip,
    PropertyInspectorPath: `ui/${name}.html`,
    Controllers: [controller],
    // O estado segue o mixer; a troca automática do host mostraria um mudo que não aconteceu.
    DisableAutomaticStates: true,
    States: images.map((image) => ({ Image: `images/${image}`, ...KEY_TITLE })),
  };
}

/** Monta o manifesto do plugin a partir da identidade em `product.json`. */
export function buildManifest(product, version) {
  const actions = [
    {
      name: "knob-volume",
      label: "Volume no botão giratório",
      tooltip: "Gire para mudar o volume de um canal ou programa e aperte para silenciar.",
      controller: "Knob",
      images: ["speaker", "speaker-muted"],
    },
    {
      name: "mute",
      label: "Silenciar canal ou programa",
      tooltip: "Liga e desliga o som de um canal ou programa.",
      controller: "Keypad",
      images: ["speaker", "speaker-muted"],
    },
    {
      name: "set-volume",
      label: "Definir volume",
      tooltip: "Leva um canal ou programa a um volume fixo.",
      controller: "Keypad",
      images: ["fader", "fader-active"],
    },
    {
      name: "output-device",
      label: "Trocar a saída de som",
      tooltip: "Muda o dispositivo em que você ouve ou alterna entre dois.",
      controller: "Keypad",
      images: ["headphones", "headphones-active"],
    },
    {
      name: "input-device",
      label: "Trocar o microfone",
      tooltip: "Muda o microfone que o app usa ou alterna entre dois.",
      controller: "Keypad",
      images: ["microphone", "microphone-active"],
    },
    {
      name: "equalizer",
      label: "Trocar o equalizador",
      tooltip: "Usa um ajuste do equalizador num canal ou alterna entre vários.",
      controller: "Keypad",
      images: ["equalizer", "equalizer-active"],
    },
    {
      name: "leveling",
      label: "Nivelar volume",
      tooltip: "Liga e desliga o nivelador de volume de um canal.",
      controller: "Keypad",
      images: ["leveling", "leveling-active"],
    },
    {
      name: "surround",
      label: "Surround em fones",
      tooltip: "Liga e desliga o surround em fones de um canal.",
      controller: "Keypad",
      images: ["surround", "surround-active"],
    },
    {
      name: "microphone-processing",
      label: "Tratamento do microfone",
      tooltip: "Controla a redução de ruído e o silêncio entre falas.",
      controller: "Keypad",
      images: ["microphone-processing", "microphone-processing-active"],
    },
    {
      name: "channel-lock",
      label: "Bloquear volume",
      tooltip: "Bloqueia e libera o volume de um canal.",
      controller: "Keypad",
      images: ["channel-lock", "channel-lock-active"],
    },
    {
      name: "streamer-mode",
      label: "Modo streamer",
      tooltip: "Liga e desliga a mixagem Live.",
      controller: "Keypad",
      images: ["streamer-mode", "streamer-mode-active"],
    },
  ];
  return {
    Name: product.name,
    Description: `Controla os canais de som do ${product.name}.`,
    Author: "Ishtar Sink",
    UUID: product.uuid,
    Version: `${version}.0`,
    Category: product.name,
    CategoryIcon: "images/category",
    Icon: "images/plugin",
    CodePath: "bin/plugin.js",
    Nodejs: { Version: "20" },
    SDKVersion: 2,
    Software: { MinimumVersion: "6.4" },
    OS: [{ Platform: "windows", MinimumVersion: "10" }],
    Actions: actions.map((definition) => action(product, definition)),
  };
}
