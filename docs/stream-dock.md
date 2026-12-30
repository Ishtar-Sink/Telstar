# Stream Dock

Plugin para Ajazz AKP03E e MiraBox. Controla o Telstar pela API local do app.

## Instalar ou atualizar

1. Baixe o `Telstar-<versão>-stream-dock.zip` da página de [versões](https://github.com/Ishtar-Sink/Telstar/releases). Use a mesma versão do app.
2. Feche o Stream Dock.
3. Extraia o arquivo em `%APPDATA%\HotSpot\StreamDock\plugins`, substituindo a pasta existente.
4. Abra o Stream Dock e arraste as ações da categoria **Telstar**.

Para remover, feche o Stream Dock e apague a pasta `dev.ishtarsink.telstar.sdPlugin`.

## Ações

| Ação | Controle | Função |
|---|---|---|
| Volume no botão giratório | Botão giratório | Girar muda o volume de um canal ou programa. Apertar silencia |
| Silenciar canal ou programa | Tecla | Liga e desliga o som |
| Definir volume | Tecla | Aplica um volume fixo a um canal ou programa |
| Bloquear volume | Tecla | Bloqueia e libera o volume de um canal em Você, na Live ou em ambas |
| Trocar a saída de som | Tecla | Seleciona uma saída ou alterna entre duas |
| Trocar o microfone | Tecla | Seleciona um microfone ou alterna entre dois |
| Trocar o equalizador | Tecla | Aplica um ajuste a um canal ou alterna entre os marcados |
| Nivelar volume | Tecla | Liga e desliga o nivelamento de um canal na força escolhida |
| Surround em fones | Tecla | Liga e desliga o surround de um canal |
| Tratamento do microfone | Tecla | Controla a redução de ruído, o tipo dela ou o silêncio entre falas |
| Modo streamer | Tecla | Liga e desliga a mixagem Live |

## Comportamento

- **Programas:** a lista traz os programas abertos e os que já têm canal, nome ou volume próprio. O volume vale para Você e Live.
- **Microfone:** a mixagem sugerida é **Live**, que atende a transmissão, o Discord e os jogos. **Ambas** também silencia o retorno da sua voz e, ao reativar, deixa o retorno mudo.
- **Volume bloqueado:** girar não tem efeito e **Definir volume** mostra um alerta. Em **Ambas**, só a mixagem livre muda.
- **Modo streamer desligado:** as teclas em **Ambas** controlam o volume que resta. As que controlam só a Live mostram "Só no modo streamer" e não têm efeito.
- **App fechado:** as teclas mostram "App fechado" e voltam ao normal quando o Telstar abre.

## Problemas

- **As teclas piscam ao trocar de janela:** no Stream Dock, verifique se o perfil está associado a todos os aplicativos. Nesse caso, ele é recarregado a cada troca. Remova a associação.
- **A tecla pede para atualizar o app:** o app e o plugin estão em versões diferentes. Atualize os dois.

O registro de erros fica em `logs/plugin.log`, na pasta do plugin.
