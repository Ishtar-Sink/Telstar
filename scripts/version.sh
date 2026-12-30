#!/usr/bin/env bash
# Escreve a versão do app.
set -euo pipefail
cargo metadata --no-deps --format-version 1 \
  | node -p 'JSON.parse(require("fs").readFileSync(0)).packages.find((it) => it.name === "telstar").version'
