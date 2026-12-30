# Desenvolvimento

## Requisitos

- Rust estável
- Node 22
- pnpm, na versão indicada em cada `package.json`

As regras, os filtros e a interface são testáveis em qualquer sistema. O app roda no Windows e no Linux.

Para compilar o app no Linux, instale também:

```bash
sudo apt install clang libpipewire-0.3-dev libwebkit2gtk-4.1-dev libgtk-layer-shell-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

## Verificações

```bash
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
pnpm --dir app/ui install
pnpm --dir app/ui typecheck
pnpm --dir app/ui test
pnpm --dir controller/stream-dock install
pnpm --dir controller/stream-dock check
```

O motor do Linux fica no recurso `pipewire` de `telstar-engine`, para o resto compilar sem as bibliotecas dele:

```bash
cargo test --locked -p telstar-engine -p telstar-guardian --features telstar-engine/pipewire
dbus-run-session -- cargo run --release -p telstar-engine --features pipewire --example linux_engine
```

O segundo comando abre um PipeWire próprio, mede as mixagens com tons e confere quedas. Não toca nada nas caixas.

A integração contínua executa as mesmas verificações. Em seguida, gera o instalador e testa instalação, atualização e remoção no Windows.

## Interface sem o app

`pnpm --dir app/ui dev` abre a interface no navegador com dados de demonstração.

| Endereço | Resultado |
|---|---|
| `/` | Mixer |
| `/?window=panel` | Painel de volumes |
| `/?tema=claro` ou `/?tema=escuro` | Tema fixo |

Com `VITE_PLATFORM=linux`, a interface é a do Linux. As imagens desta documentação vêm desses dados e ficam em `docs/imagens`, uma por tema.

## Pacotes

| Comando | Resultado | Onde roda |
|---|---|---|
| `scripts/package.sh` | Pasta do app em `dist/Telstar`, com o alvo `x86_64-pc-windows-gnu` | Linux |
| `scripts/linux-package.sh` | Pacote `.deb` em `dist/linux` | Ubuntu 24.04 ou Pop!_OS 24.04 |
| `scripts/installer.sh` | Instalador e plugin em `dist/instalador` | Windows, pelo Git Bash |

O plugin do Stream Dock é descrito em [controller/stream-dock](../controller/stream-dock/README.md).

## Publicar uma versão

1. Atualize `version` em `Cargo.toml` e em `controller/stream-dock/package.json`.
2. Escreva `docs/versoes/<versão>.md`. O texto vira a descrição da versão no GitHub.
3. Faça o commit e envie a tag `v<versão>`.

O fluxo `release.yml` testa, gera o instalador e o pacote do Linux e publica como pré-lançamento.
