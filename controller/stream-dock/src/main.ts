import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { KeyImage } from "./actions/action";
import { HostConnection } from "./host/host-connection";
import { KeyDisplay } from "./host/key-display";
import { parseLaunchArguments } from "./host/launch-arguments";
import { FileLogger } from "./logger";
import { MixerApi } from "./mixer/mixer-api";
import { MixerClient } from "./mixer/mixer-client";
import { Plugin } from "./plugin";

const pluginFolder = join(__dirname, "..");
const logger = new FileLogger(join(pluginFolder, "logs", "plugin.log"));

const images = new Map<KeyImage, string>();
function loadImage(image: KeyImage): string {
  let encoded = images.get(image);
  if (encoded === undefined) {
    const png = readFileSync(join(pluginFolder, "images", `${image}@2x.png`));
    encoded = `data:image/png;base64,${png.toString("base64")}`;
    images.set(image, encoded);
  }
  return encoded;
}

function exitOnFatal(error: unknown): void {
  logger.error(`Erro fatal: ${error instanceof Error ? error.stack : error}`);
  process.exit(1);
}
process.on("uncaughtException", exitOnFatal);
process.on("unhandledRejection", exitOnFatal);

const mixer = new MixerClient(new MixerApi(process.env.MIXER_API_URL), logger, () =>
  plugin.handleMixerChange(),
);
const host = new HostConnection(
  parseLaunchArguments(process.argv),
  {
    onEvent: (event) => plugin.handleHostEvent(event),
    // Sem o host não há o que controlar, e o processo não pode ficar órfão.
    onClosed: () => process.exit(0),
  },
  logger,
);
const display = new KeyDisplay((command) => host.send(command), loadImage);
const plugin = new Plugin(mixer, display, (command) => host.send(command), logger);
mixer.start();
