# Telstar

Mixer de áudio para Windows 11 e Linux com canais por programa e duas mixagens independentes: a que você ouve (**Você**) e a que vai para a transmissão (**Live**).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/mixer-escuro.png">
  <img src="docs/imagens/mixer-claro.png" alt="Tela do mixer: Geral, canais e microfone, cada um com os volumes Você e Live">
</picture>

> **Versão de teste.** Mantenha o mixer atual instalado até confirmar que o Telstar funciona no seu computador.

## Recursos

| Recurso | Descrição |
|---|---|
| Canais | Quantidade livre. Cada programa é direcionado a um canal |
| Mixagens | Volume, mudo e bloqueio separados para Você e Live. Sem transmissão, o modo streamer desliga a segunda |
| Volume por programa | Painel ao lado do relógio, sem abrir o mixer |
| Equalizador | 31 faixas por canal e 50 ajustes prontos |
| Nivelamento | Reduz a diferença entre trechos baixos e altos |
| Surround em fones | Reproduz a direção dos sons de jogos e filmes em 5.1 ou 7.1. Só no Windows |
| Microfone | Redução de ruído, silêncio entre falas e teste com gravação |
| Stream Dock | Plugin para Ajazz AKP03E e MiraBox. Só no Windows |
| Recuperação | Se o app falhar, o som volta à saída física com o volume limitado |

O Telstar não exige conta e não coleta dados. A API local só aceita conexões do próprio computador.

## Instalar

### Windows

Requisitos: Windows 11 e o [VB-CABLE](https://vb-audio.com/Cable/), gratuito. A live e o microfone tratado exigem cabos adicionais.

1. Instale o VB-CABLE e reinicie o Windows.
2. Baixe e execute o `Telstar-<versão>-instalador.exe` da página de [versões](https://github.com/Ishtar-Sink/Telstar/releases).
3. Em **Configurações › Dispositivos**, clique em **Selecionar cabos automaticamente** e selecione a saída e o microfone.
4. Em **Configurações › Sistema**, ative **Usar o Telstar como saída padrão**.

O procedimento completo, com OBS e Discord, está no [guia de instalação](docs/instalacao.md).

### Linux

Requisitos: Pop!_OS 24.04 ou Ubuntu 24.04. Os dispositivos virtuais são criados pelo Telstar.

1. Baixe o `Telstar-<versão>-linux-amd64.deb` da página de [versões](https://github.com/Ishtar-Sink/Telstar/releases).
2. Instale com `sudo apt install ./Telstar-*-linux-amd64.deb`.
3. Em **Configurações › Dispositivos**, selecione a saída e o microfone.
4. Em **Configurações › Sistema**, ative **Usar o Telstar como saída padrão**.

As diferenças em relação ao Windows estão no [guia do Linux](docs/linux.md).

## Documentação

### Uso

| Guia | Conteúdo |
|---|---|
| [Instalação](docs/instalacao.md) | Cabos virtuais, primeira configuração, OBS, atualização e remoção |
| [Linux](docs/linux.md) | Instalação, dispositivos virtuais, OBS e diferenças em relação ao Windows |
| [Mixer](docs/mixer.md) | Canais, mixagens, programas, bloqueio, painel e avisos na tela |
| [Equalizador e nivelamento](docs/equalizador.md) | Faixas, ajustes prontos e nivelamento de volume |
| [Surround em fones](docs/surround.md) | Formato do cabo, ajustes do jogo e limites |
| [Microfone](docs/microfone.md) | Tipos de redução de ruído, limiar e teste |
| [Chamadas](docs/chamadas.md) | Configuração para o Teams e programas semelhantes |
| [Stream Dock](docs/stream-dock.md) | Instalação do plugin e ações disponíveis |
| [Solução de problemas](docs/solucao-de-problemas.md) | Falhas comuns, limites conhecidos e arquivos de registro |

### Desenvolvimento

| Documento | Conteúdo |
|---|---|
| [Desenvolvimento](docs/desenvolvimento.md) | Requisitos, testes, geração do instalador e publicação |
| [Arquitetura](docs/arquitetura.md) | Caminho do som, módulos, API local e processamento |
| [Notas de versão](docs/versoes) | Mudanças de cada versão |

## Telas

| Tema claro | Tema escuro |
|---|---|
| ![Mixer no tema claro](docs/imagens/mixer-claro.png) | ![Mixer no tema escuro](docs/imagens/mixer-escuro.png) |
| ![Equalizador no tema claro](docs/imagens/equalizador-claro.png) | ![Equalizador no tema escuro](docs/imagens/equalizador-escuro.png) |
| ![Painel de volumes no tema claro](docs/imagens/painel-claro.png) | ![Painel de volumes no tema escuro](docs/imagens/painel-escuro.png) |

## Licença

[AGPL-3.0](LICENSE). A redução de ruído avançada usa o modelo [DPDFNet](https://github.com/ceva-ip/DPDFNet), da Ceva, sob [Apache-2.0](crates/engine/models/LICENSE-dpdfnet). O surround usa as [medições KEMAR](https://sound.media.mit.edu/resources/KEMAR.html) de Bill Gardner e Keith Martin, do MIT Media Lab.
