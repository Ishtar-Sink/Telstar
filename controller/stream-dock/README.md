# Plugin do Telstar para Stream Dock

Controla o mixer pelo Stream Dock (Ajazz AKP03E e MiraBox), pela API local do app. O aviso na tela e o som de mudo ficam no app, não aqui.

| Ação | Onde | O que faz |
|---|---|---|
| Volume no botão giratório | Botão giratório | Girar muda o volume de um canal ou programa; apertar silencia |
| Silenciar canal ou programa | Tecla | Liga e desliga o som |
| Definir volume | Tecla | Leva um canal ou programa a um volume fixo |
| Trocar a saída de som | Tecla | Usa uma saída escolhida ou alterna entre duas |
| Trocar o microfone | Tecla | Usa um microfone escolhido ou alterna entre dois |
| Trocar o equalizador | Tecla | Usa um ajuste num canal ou alterna entre os marcados |
| Nivelar volume | Tecla | Liga o nivelador de um canal, com a força escolhida, ou desliga |
| Tratamento do microfone | Tecla | Liga e desliga a redução de ruído, alterna entre leve e avançada ou liga o silêncio entre falas |
| Bloquear volume | Tecla | Bloqueia e libera o volume de um canal, em Você, na Live ou em ambas |

O volume de um programa vale para Você e para a Live. A lista traz os programas abertos e os que têm canal, nome ou volume próprio no app. Controlar programas exige o Telstar 0.6.0 ou mais novo.

No canal do microfone, a mixagem sugerida é **Live**, que vale para a transmissão, o Discord e os jogos. **Ambas** silencia também o retorno da sua voz e, ao voltar, deixa o retorno mudo.

Com o volume bloqueado no app, girar não faz nada e **Definir volume** mostra um alerta. Em **Ambas**, só a mixagem livre muda. O mudo continua funcionando.

## Instalar

1. Rode `pnpm install` e `pnpm build`.
2. Feche o Stream Dock.
3. Copie a pasta `dist/dev.ishtarsink.telstar.sdPlugin` para `%APPDATA%\HotSpot\StreamDock\plugins`.
4. Abra o Stream Dock e arraste as ações da categoria **Telstar**.

O plugin antigo do Sonar pode continuar instalado. Para atualizar, repita os passos; para remover, apague a pasta.

Com o app fechado, as teclas mostram "App fechado" e voltam sozinhas quando ele abre. Os erros ficam em `logs/plugin.log`, dentro da pasta do plugin.

## Desenvolver

- `pnpm check`: tipos, build e testes. O teste de integração abre o `plugin.js` gerado contra um Stream Dock e um mixer de mentira.
- `product.json`: único lugar do nome do produto e do UUID no código.
- `src/host`: conexão com o Stream Dock. `src/mixer`: conexão com o app. `src/actions`: um arquivo por ação, sem E/S. `src/inspector`: a tela de configuração.
- `assets/images`: ícones em SVG, convertidos para PNG no build.
