# Plugin do Telstar para Stream Dock

Controla o mixer pela API local do app. As ações e a instalação da versão publicada estão em [docs/stream-dock.md](../../docs/stream-dock.md). O aviso na tela e o som de mudo pertencem ao app.

## Gerar e instalar

1. Execute `pnpm install` e `pnpm build`.
2. Feche o Stream Dock.
3. Copie a pasta `dist/dev.ishtarsink.telstar.sdPlugin` para `%APPDATA%\HotSpot\StreamDock\plugins`.
4. Abra o Stream Dock.

## Desenvolver

- `pnpm check`: tipos, build e testes. O teste de integração executa o `plugin.js` gerado contra um Stream Dock e um mixer simulados.
- `product.json`: único lugar do nome do produto e do UUID no código.
- `src/host`: conexão com o Stream Dock. `src/mixer`: conexão com o app. `src/actions`: um arquivo por ação, sem E/S. `src/inspector`: a tela de configuração.
- `assets/images`: ícones em SVG, convertidos para PNG no build.
