# Solução de problemas

Os caminhos e cabos citados são os do Windows. Para o Linux, ver o [guia do Linux](linux.md).

## Falhas comuns

| Sintoma | O que verificar |
|---|---|
| O programa não aparece no mixer | Ele usa outra saída. No Windows, em **Sistema › Som › Mixer de volume**, volte a saída dele para **Padrão** |
| O programa aparece, mas não tem som | O som pode ser marcado como chamada. Ver [Chamadas](chamadas.md) |
| O programa toca baixo mesmo em 100% | O volume dele no mixer do Windows se multiplica com o do Telstar. Volte-o a 100% |
| Os sons do Windows não entram no canal Sistema | O cabo precisa ser a saída padrão. Ative **Usar o Telstar como saída padrão** |
| O surround não tem efeito | O cabo dos programas precisa estar em 7.1, a saída precisa ser fone e o jogo precisa tocar em 5.1 ou 7.1. Ver [Surround em fones](surround.md) |
| O volume não muda | O controle pode estar bloqueado. Clique nele com o botão direito e selecione **Desbloquear volume** |
| O OBS não recebe som | O **Modo streamer**, no alto da janela, precisa estar ligado |
| A transmissão tem som duplicado | O OBS está capturando outra fonte além de **CABLE-A Output** |
| Um dispositivo está **Com falha** | Leia o motivo em **Configurações › Dispositivos**. O Telstar tenta reconectar sozinho |
| O filtro da NVIDIA não abre | Confira o driver e se o componente é da mesma série da placa. Ver [Microfone](microfone.md#componente-da-nvidia) |
| As teclas do Stream Dock piscam ou falham | Ver [Stream Dock](stream-dock.md#problemas) |

## Limites conhecidos

- O som chega à saída física com cerca de 55 a 65 ms de atraso.
- A redução de ruído acrescenta à voz de 10 a 70 ms, conforme o [tipo](microfone.md#redução-de-ruído).
- O surround funciona só em fones e com programas em 5.1 ou 7.1. Nas caixas e na Live, o som é estéreo.
- O instalador não é assinado.
- O tipo NVIDIA continua ocupando memória durante a pausa da redução de ruído. Ela é liberada quando o Telstar reabre com outro tipo.

## Arquivos

| Conteúdo | Local |
|---|---|
| Configurações | `%APPDATA%\dev.ishtarsink.telstar\state.json` |
| Registros do app | `%LOCALAPPDATA%\dev.ishtarsink.telstar\logs` |
| Registro do plugin | `logs/plugin.log`, na pasta do plugin |

Para relatar um problema, abra uma [issue](https://github.com/Ishtar-Sink/Telstar/issues) com a versão, os passos para reproduzir e o trecho do registro. Confira se o trecho não traz informações pessoais: os registros podem conter nomes de dispositivos e de programas.
