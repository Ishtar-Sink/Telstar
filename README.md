# Telstar

Mixer de som para Windows 11, com um volume para cada tipo de programa e duas mixagens independentes: a que **você** ouve e a que vai para a **live**.

> **Versão de teste.** Mantenha seu mixer atual instalado até confirmar que tudo funciona no seu PC.

## O que faz

- **Canais livres:** jogo, chat, mídia e quantos mais você criar. Cada programa entra no canal que você escolher, com o nome que você quiser.
- **Modo live:** cada canal tem um volume para você e outro para a transmissão.
- **Volume por programa:** clique no ícone ao lado do relógio e ajuste cada programa, canal e o volume geral sem abrir o mixer.
- **Volume bloqueado:** clique com o botão direito num controle para travar só aquele volume, em Você ou na Live. O mudo continua livre.
- **Equalizador:** 31 faixas em cada canal, com ajustes prontos para jogos, música, filmes, vídeos e voz, e os que você salvar.
- **Volume nivelado:** em cada canal, de 0 a 100%, reduz a diferença entre a fala baixa e a música alta.
- **Microfone:** redução de ruído com três tipos e força ajustável, silêncio entre falas e um mudo que vale também no Discord e no Teams. O teste grava 8 segundos e toca o antes e o depois.
- **Aviso na tela:** mostra o volume ao mudar e avisa quando o microfone está mudo.
- **Volta segura:** se o app fechar ou cair, um vigia baixa o volume e devolve o som às suas caixas. É opcional.
- **Stream Dock:** plugin próprio para Ajazz AKP03E e MiraBox, com volume de canais e programas, equalizador, nivelamento e microfone.

Sem conta, sem telemetria e sem anúncios. A API do app só atende o próprio computador.

## Instalar

1. Instale os cabos virtuais da [VB-Audio](https://vb-audio.com/Cable/) e reinicie o Windows. Eles não vêm com o Telstar.

   | Cabo | Para quê | Preço |
   |---|---|---|
   | VB-CABLE | Receber o som dos programas. Obrigatório | Gratuito |
   | VB-CABLE A+B | A: som da live. B: microfone tratado ou entrada de chamadas | Pago |

2. Baixe o `Telstar-<versão>-instalador.exe` em [Releases](https://github.com/Ishtar-Sink/Telstar/releases) e abra. Não precisa de administrador.
3. O instalador ainda não é assinado, então o Windows pode mostrar "O Windows protegeu o computador". Clique em **Mais informações** e em **Executar assim mesmo**. O `SHA256SUMS.txt` da mesma página serve para conferir o arquivo.
4. No Telstar, abra **Configurações › Dispositivos**, clique em **Selecionar cabos automaticamente** e selecione as caixas e o microfone.
5. Abaixe o volume das caixas e ligue **Usar o Telstar como saída padrão**.

Nos outros programas:

| Programa | O que escolher |
|---|---|
| Discord, Teams e jogos | Microfone **CABLE-B Output** |
| OBS | Captura de entrada de áudio **CABLE-A Output** |

Se um programa não aparecer no mixer, ele está preso a outra saída. No Windows, abra **Sistema › Som › Mixer de volume** e volte a saída dele para **Padrão**.

### Chamadas do Teams

O Windows não entrega a outros programas o som que o Teams marca como chamada. Para ele passar pelo Telstar, use o segundo cabo como **Entrada de chamadas**:

1. Em **Configurações › Dispositivos**, deixe **Microfone tratado** em **Nenhum** e selecione **CABLE-B Input** em **Entrada de chamadas**.
2. No Teams, selecione **CABLE-B Input** como viva-voz e **CABLE-A Output** como microfone.
3. Nos programas que usavam **CABLE-B Output** como microfone, selecione **CABLE-A Output**.
4. No mixer, silencie na **Live** o canal das chamadas. Sem isso, os outros participantes ouvem a própria voz de volta. Tudo o que ficar ligado na Live vai para a chamada.

O som aparece como **Chamadas**, no canal Chat. Serve para qualquer programa que deixe selecionar a saída, mas só é necessário nos que ficam mudos no mixer.

### Redução de ruído da NVIDIA

É opcional e exige uma placa RTX. Baixe o **Audio Effects SDK** da série da sua placa na [página da NVIDIA](https://www.nvidia.com/en-us/geforce/broadcasting/broadcast-sdk/resources/), instale e selecione **NVIDIA** em **Configurações › Microfone**. O programa NVIDIA Broadcast não é usado.

Para o Stream Dock, extraia o `Telstar-<versão>-stream-dock.zip` em `%APPDATA%\HotSpot\StreamDock\plugins` com o Stream Dock fechado.

## Limites conhecidos

- O som chega às caixas com cerca de 55 a 65 ms de atraso.
- A redução de ruído avançada atrasa a sua voz em 50 ms; a leve, em 10 ms; a da NVIDIA, em 70 ms.
- Os sons do Windows só entram no canal Sistema quando o cabo é a saída padrão.
- Ainda não há som surround.

## Desenvolver

Precisa de Rust, Node 22 e pnpm. A lógica roda e é testada no Linux; o app, só no Windows.

```bash
cargo test
pnpm --dir app/ui install && pnpm --dir app/ui test
pnpm --dir controller/stream-dock install && pnpm --dir controller/stream-dock check
```

- `scripts/package.sh`: gera a pasta do app a partir do Linux, com o alvo `x86_64-pc-windows-gnu`.
- `scripts/installer.sh`: gera o instalador, no Windows.
- [docs/arquitetura.md](docs/arquitetura.md): as partes, a API local e o vigia.

**Publicar uma versão:** mude `version` no `Cargo.toml`, escreva `docs/versoes/<versão>.md` e envie a tag `v<versão>`. A pipeline testa, gera o instalador e publica.

## Licença

[AGPL-3.0](LICENSE). A redução de ruído avançada usa o modelo [DPDFNet](https://github.com/ceva-ip/DPDFNet), da Ceva, sob [Apache-2.0](crates/engine/models/LICENSE-dpdfnet).
