import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { Resvg } from "@resvg/resvg-js";
import { build } from "esbuild";
import { buildManifest } from "./manifest.mjs";

const root = join(import.meta.dirname, "..");
const readJson = (file) => JSON.parse(readFileSync(join(root, file), "utf8"));
const writeJson = (path, value) => writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);

const product = readJson("product.json");
const { version } = readJson("package.json");
const output = join(root, "dist", `${product.uuid}.sdPlugin`);

function renderImages() {
  const source = join(root, "assets", "images");
  mkdirSync(join(output, "images"));
  for (const file of readdirSync(source)) {
    const svg = readFileSync(join(source, file), "utf8");
    for (const [suffix, zoom] of [["", 1], ["@2x", 2]]) {
      const png = new Resvg(svg, { fitTo: { mode: "zoom", value: zoom } }).render().asPng();
      writeFileSync(join(output, "images", `${basename(file, ".svg")}${suffix}.png`), png);
    }
  }
}

rmSync(join(root, "dist"), { recursive: true, force: true });
mkdirSync(join(output, "bin"), { recursive: true });

await build({
  entryPoints: [join(root, "src/main.ts")],
  outfile: join(output, "bin/plugin.js"),
  bundle: true,
  platform: "node",
  target: "node20",
  format: "cjs",
  // Aceleradores opcionais do `ws`, que funciona sem eles.
  external: ["bufferutil", "utf-8-validate"],
});
await build({
  entryPoints: [join(root, "src/inspector/inspector.ts")],
  outfile: join(output, "ui/inspector.js"),
  bundle: true,
  platform: "browser",
  // Versão do Chromium embutido no Stream Dock AJAZZ.
  target: "chrome109",
  format: "iife",
});

cpSync(join(root, "assets/ui"), join(output, "ui"), { recursive: true });
renderImages();
writeJson(join(output, "manifest.json"), buildManifest(product, version));
writeJson(join(output, "bin/package.json"), { type: "commonjs" });
console.log(output);
