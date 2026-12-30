#!/usr/bin/env bash
# Gera em `dist/linux` o pacote `.deb`. Roda no Ubuntu 24.04 ou no Pop!_OS 24.04, com as bibliotecas
# listadas em `docs/desenvolvimento.md`, depois do `pnpm install` em `app/ui`.
set -euo pipefail
cd "$(dirname "$0")/.."

target=x86_64-unknown-linux-gnu
output=${CARGO_TARGET_DIR:-target}/$target/release
version=$(scripts/version.sh)

VITE_PLATFORM=linux pnpm --dir app/ui build
cargo build --release --locked --target "$target" -p telstar-guardian
mkdir -p app/src-tauri/installer/bin
cp "$output/telstar-guardian" "app/src-tauri/installer/bin/telstar-guardian-$target"
(cd app && ui/node_modules/.bin/tauri build --target "$target" --config src-tauri/installer/tauri.linux.conf.json)

rm -rf dist/linux
mkdir -p dist/linux
cp "$output/bundle/deb/Telstar_${version}_amd64.deb" "dist/linux/Telstar-$version-linux-amd64.deb"
