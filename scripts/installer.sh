#!/usr/bin/env bash
# Gera em `dist/instalador` o instalador do Windows e o plugin do Stream Dock. Roda no Windows, pelo
# Git Bash, depois do `pnpm install` nas duas pastas.
set -euo pipefail
cd "$(dirname "$0")/.."

target=x86_64-pc-windows-msvc
version=$(cargo metadata --no-deps --format-version 1 \
  | node -p 'JSON.parse(require("fs").readFileSync(0)).packages.find((it) => it.name === "telstar").version')

pnpm --dir app/ui build
cargo build --release --target "$target" -p telstar-guardian
mkdir -p app/src-tauri/installer/bin
cp "target/$target/release/telstar-guardian.exe" "app/src-tauri/installer/bin/telstar-guardian-$target.exe"
(cd app && ui/node_modules/.bin/tauri build --target "$target" --config src-tauri/installer/tauri.conf.json)

pnpm --dir controller/stream-dock build

rm -rf dist/instalador
mkdir -p dist/instalador
cp "target/$target/release/bundle/nsis/"*-setup.exe "dist/instalador/Telstar-$version-instalador.exe"
(cd controller/stream-dock/dist && 7z a -tzip "../../../dist/instalador/Telstar-$version-stream-dock.zip" dev.ishtarsink.telstar.sdPlugin >/dev/null)
(cd dist/instalador && sha256sum Telstar-* > SHA256SUMS.txt)
