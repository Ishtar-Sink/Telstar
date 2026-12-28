#!/usr/bin/env bash
# Gera em `dist/Telstar` a pasta que roda no Windows: app, vigia e carregador do WebView2.
set -euo pipefail
cd "$(dirname "$0")/.."

target=x86_64-pc-windows-gnu
pnpm --dir app/ui build
cargo build --release --target "$target" -p telstar -p telstar-guardian --features telstar/custom-protocol

rm -rf dist/Telstar
mkdir -p dist/Telstar
cp "target/$target/release/"{telstar.exe,telstar-guardian.exe,WebView2Loader.dll} dist/Telstar/
