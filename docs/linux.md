# Linux

O Telstar para Linux usa o PipeWire e cria os próprios dispositivos virtuais. Não é preciso instalar cabos.

> **Primeira versão para Linux.** Foi testada em ambiente virtual, com dispositivos simulados. Ainda não foi testada com placa de som, fone USB ou Bluetooth.

## Requisitos

- Pop!_OS 24.04, Ubuntu 24.04 ou outra distribuição baseada neles, em 64 bits
- PipeWire com WirePlumber, o padrão nesses sistemas

## Instalar

1. Baixe o `Telstar-<versão>-linux-amd64.deb` da página de [versões](https://github.com/Ishtar-Sink/Telstar/releases).
2. Na pasta do arquivo, execute:

```bash
sudo apt install ./Telstar-*-linux-amd64.deb
```

3. Abra o Telstar pelo menu de aplicativos.

## Primeira configuração

1. No alto da janela, deixe **Modo streamer** ligado só se você transmite.
2. Em **Configurações › Dispositivos**, selecione a saída em **Caixas ou fone** e a entrada em **Microfone**.
3. Abaixe o volume da saída física.
4. Em **Configurações › Sistema**, ative **Usar o Telstar como saída padrão**.

## Dispositivos virtuais

| Dispositivo | Uso |
|---|---|
| Telstar | Saída padrão. Recebe o som dos programas |
| Telstar Live | Mixagem Live. No OBS, selecione em **Captura de entrada de áudio** |
| Telstar Microfone | Voz processada. Selecione como microfone no Discord e nos jogos |

No OBS, desative as demais fontes de áudio do computador e do microfone. A mixagem Live já contém os dois.

## Painel de volumes

Clique no ícone do Telstar na barra do sistema e selecione **Volumes**. No Linux, o clique no ícone abre só o menu. Para fechar o painel, selecione **Volumes** de novo.

## Diferenças em relação ao Windows

| Recurso | No Linux |
|---|---|
| Surround em fones | Indisponível. Todo o som é estéreo |
| Redução de ruído NVIDIA | Indisponível. Os tipos Leve e Avançada funcionam |
| Stream Dock | O programa da Ajazz não existe para Linux. O plugin não foi testado com alternativas |
| Avisos na tela | Exigem COSMIC, KDE, um compositor wlroots ou uma sessão X11. No GNOME com Wayland, a posição não é respeitada |
| Chamadas | Não exigem configuração. O som do Teams é captado como o de qualquer programa |

## Atualizar e remover

Para atualizar, instale o novo pacote, feche o Telstar por **Sair e restaurar a saída de áudio** e abra de novo. As configurações são mantidas.

Para remover, feche o Telstar pelo mesmo menu e execute:

```bash
sudo apt remove telstar
```

## Arquivos

| Conteúdo | Local |
|---|---|
| Configurações | `~/.config/dev.ishtarsink.telstar/state.json` |
| Registros | `~/.local/share/dev.ishtarsink.telstar/logs` |

## Se o som não voltar

O Telstar devolve o som à saída física ao fechar ou falhar. Se isso não acontecer, selecione a saída nas configurações de som do sistema ou execute:

```bash
systemctl --user restart pipewire pipewire-pulse wireplumber
```
