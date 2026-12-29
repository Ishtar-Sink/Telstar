# Desenvolvimento

## Requisitos

- Rust estável
- Node 22
- pnpm, na versão indicada em cada `package.json`

As regras, os filtros e a interface são testáveis no Linux. O app só roda no Windows.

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

A integração contínua executa as mesmas verificações. Em seguida, gera o instalador e testa instalação, atualização e remoção no Windows.

## Interface sem o app

`pnpm --dir app/ui dev` abre a interface no navegador com dados de demonstração.

| Endereço | Resultado |
|---|---|
| `/` | Mixer |
| `/?window=panel` | Painel de volumes |
| `/?tema=claro` ou `/?tema=escuro` | Tema fixo |

As imagens desta documentação vêm desses dados e ficam em `docs/imagens`, uma por tema.

## Pacotes

| Comando | Resultado | Onde roda |
|---|---|---|
| `scripts/package.sh` | Pasta do app em `dist/Telstar`, com o alvo `x86_64-pc-windows-gnu` | Linux |
| `scripts/installer.sh` | Instalador e plugin em `dist/instalador` | Windows, pelo Git Bash |

O plugin do Stream Dock é descrito em [controller/stream-dock](../controller/stream-dock/README.md).

## Publicar uma versão

1. Atualize `version` em `Cargo.toml` e em `controller/stream-dock/package.json`.
2. Escreva `docs/versoes/<versão>.md`. O texto vira a descrição da versão no GitHub.
3. Faça o commit e envie a tag `v<versão>`.

O fluxo `release.yml` testa, gera o instalador e publica como pré-lançamento.
