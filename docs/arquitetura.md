# Arquitetura do Telstar

Mixer de som para Windows e Linux com duas mixagens independentes: a que você ouve (`monitor`) e a da transmissão (`stream`).

## Caminho do som

1. O Windows toca tudo num cabo virtual (papel `sink`), que não chega a caixa nenhuma.
2. O motor captura **cada programa** separado, pela API oficial de captura por processo, e o entrega ao canal dele. Não há um dispositivo por canal, então os canais são ilimitados.
3. Cada saída soma os canais com o ganho da mixagem dela: `monitor` vai para as caixas e `stream` para o cabo que o OBS captura.
4. O microfone físico passa pela redução de ruído e pelo gate e sai também num cabo próprio (`virtualMicrophone`), que o Discord e os jogos usam.

Cada programa passa pelo equalizador e pelo nivelador do canal dele antes dos ganhos, então os dois ajustes valem nas duas mixagens.

Um controle nunca move outro. Os volumes só se multiplicam: `ganho = programa³ × canal³ × geral³`. O do programa vale nas duas mixagens e entra depois do nivelador, que senão o desfaria. Fica em `MixerState::application_levels`, só para quem não está em 100%.

## Partes

| Parte | Papel |
|---|---|
| `crates/core` | Regras puras: estado, comandos e a porta `AudioEngine`. Sem E/S |
| `crates/engine` | Implementa `AudioEngine` com WASAPI e com PipeWire. O grafo e os filtros são os mesmos nos dois |
| `crates/service` | `MixerService` (estado, gravação, eventos) e a API HTTP local |
| `crates/guardian` | O vigia: abre o app, confere a saúde e troca a saída padrão com segurança |
| `app/src-tauri` | Casca de desktop: janela, bandeja, painel de volumes, janelas de sobreposição e comandos para a interface |
| `app/ui` | Interface em React com a Vega: a tela do mixer, o painel e a sobreposição |

As dependências apontam para `core`. Toda mudança de estado é um `Command`, venha da interface, da API ou do controlador.

## No Linux

O caminho do som é o mesmo. Mudam as pontas, em `crates/engine/src/pipewire`:

- O motor cria os dispositivos virtuais: `telstar.sink`, `telstar.live`, `telstar.microphone` e, se escolhido, `telstar.calls`. `AudioEngine::own_devices` diz a função de cada um, e o serviço os coloca nela ao abrir.
- Cada programa é capturado no nó dele. `telstar.sink` só dá a ele um lugar para tocar.
- `telstar.sink` continua a existir se o motor cair (`object.linger`). Sem isso, o PipeWire passaria os programas às caixas antes de o vigia baixar o volume. O vigia o remove ao sair.
- Os outros três somem com o motor.
- Todo o som é estéreo. O PipeWire espalha programas em estéreo pelos canais extras, e o surround precisaria distinguir os dois casos.

O vigia usa `pactl` para a saída padrão e os volumes, uma trava em `XDG_RUNTIME_DIR` para haver um só e o `SIGTERM` como fim de sessão (`crates/guardian/src/linux`).

No Wayland, um programa não posiciona as próprias janelas. O painel e os avisos usam o protocolo *layer shell* (`app/src-tauri/src/layer_shell.rs`), quando o compositor o tem.

## API local

`http://127.0.0.1:7417`, só nesta máquina. JSON em camelCase. Pedidos com `Host` diferente de `127.0.0.1:7417` ou `localhost:7417`, ou com cabeçalho `Origin`, são recusados com 403, para que uma página aberta no navegador não controle o mixer.

| Rota | O que faz |
|---|---|
| `GET /v1/health` | `{"audible": bool}`: verdadeiro só com `sink` e `monitor` funcionando |
| `GET /v1/state` | O `MixerState` inteiro |
| `GET /v1/devices` | `AudioDevice[]` |
| `GET /v1/applications` | Os programas abertos, `AudioApplication[]`. Desde a 0.6.0 |
| `GET /v1/equalizer-presets` | Os ajustes que vêm com o app, `EqualizerPreset[]`. Os do usuário estão em `MixerState::equalizer_presets` |
| `POST /v1/commands` | Recebe um `Command`; responde com o `MixerState` novo. Erro de regra: 422 com `{"error": "..."}` |
| `GET /v1/events` | Server-Sent Events: evento `state` com o `MixerState`, um na conexão e um a cada mudança |

Exemplos de comando:

```json
{"type":"adjustVolume","target":"media","mix":"monitor","delta":0.02}
{"type":"toggleMuted","target":"mic","mix":"both"}
{"type":"adjustApplicationVolume","executable":"discord.exe","delta":-0.05}
{"type":"setApplicationMuted","executable":"spotify.exe","muted":true}
{"type":"setDevice","role":"monitor","device":"{0.0.0.00000000}.{...}"}
{"type":"applyEqualizerPreset","channel":"game","preset":"footsteps"}
{"type":"setLeveling","channel":"media","strength":0.6}
{"type":"cycleEqualizerPreset","channel":"game","presets":["footsteps","immersive"]}
```

Mudanças de nível vindas da API mostram a sobreposição; as feitas na própria interface, não.

## Interface e Tauri

Comandos (`invoke`): `get_state`, `get_devices`, `get_applications`, `get_application_icon` (com `{executable}`; devolve os bytes do PNG, ou nada), `get_status`, `get_meters`, `get_equalizer_presets`, `get_microphone_test`, `control_microphone_test` (com `{action}`) e `execute` (com `{command}`; devolve o estado novo). Do painel: `resize_panel` (com `{height}`), `hide_panel` e `open_mixer`.

Eventos: `mixer://state` (`MixerState`), `mixer://level-feedback` (`LevelFeedback`).

Janelas: `main`; `panel`, os volumes ao lado do relógio; `overlay-volume` e `overlay-microphone`, transparentes, sempre no topo e que não recebem clique. Todas carregam o mesmo pacote e escolhem a tela pelo rótulo da janela. O Rust posiciona, mostra e esconde a janela do microfone conforme o estado e mostra a de volume a cada `level-feedback`; a página desenha o conteúdo e, na de volume, faz o esmaecer depois de 1,5 s e pede `hide_volume_overlay` ao final.

Uma janela que consulta o motor só se esconde por `window::hide`, que esconde também a página. Sem isso, ela segue desenhando e consultando.

### Painel da bandeja

- Um clique no ícone abre ou fecha o painel; o duplo abre o mixer; o direito, o menu. O primeiro toque do duplo já abre o painel, para o clique simples não esperar o prazo do Windows.
- A página mede o conteúdo e pede `resize_panel`. O Rust encosta a janela no canto da barra de tarefas, no monitor do clique (`app/src-tauri/src/panel.rs`).
- Perder o foco ou apertar Esc fecha o painel.
- Geral e canais mudam só a mixagem `monitor`. Só entram os programas que passam pelo Telstar.
- Os ícones vêm do executável (`crates/engine/src/wasapi/icon.rs`).

## Volume bloqueado

Com `MixerState::streamer_mode` desligado, cada canal tem só a mixagem de `ChannelKind::main_mix`: `monitor` nos programas e no geral, `stream` no microfone, que é o nível enviado ao cabo dele. Comandos em `both` agem nela, e os da outra são recusados com 422. O motor usa `active_devices`, que solta o cabo da Live. Nada é apagado, então religar devolve os níveis e o cabo.

Cada mixagem de um canal ou do geral tem o próprio bloqueio, em `Level::locked`, que muda por `setVolumeLocked`. `setVolume` e `adjustVolume` pulam a mixagem bloqueada; se todas as pedidas estiverem bloqueadas, o comando é recusado com 422. O mudo e o volume dos programas continuam livres. A troca da saída ainda restaura o volume geral daquela saída.

Até a 0.7.0, o bloqueio valia para o canal inteiro. Ao abrir um estado salvo assim, o serviço bloqueia as duas mixagens.

## Nivelador de volume

`Channel::leveling`, de 0 a 1, aproxima o som baixo do alto em cada programa do canal (`crates/engine/src/dsp/leveler.rs`).

- **Medida:** volume percebido em LUFS, com a ponderação K da ITU-R BS.1770. Vale a maior entre uma média lenta (0,4 s) e uma rápida (10 ms) com 4 dB de desconto.
- **Ganho:** `força × (-20 LUFS - medida)`, entre +15 e -30 dB. Equivale a um compressor de razão `1 / (1 - força)`.
- **Tempo:** desce em 3 ms e sobe a 8 dB por segundo. Abaixo de -45 LUFS o ganho só pode descer, para não amplificar o fundo.
- Não soma atraso. Em 0, o som passa sem mudança nenhuma.
- Cada programa tem a própria medida: um alto não abaixa o outro no mesmo canal.
- Fica antes do volume do canal, senão desfaria a escolha do usuário. O limitador da saída segura os picos.

## Surround em fones

`Channel::surround` liga o efeito no canal. A conversão fica em `crates/engine/src/dsp/surround.rs`, no lado da captura.

- **Captura:** sempre em 8 canais, mesmo para programas em estéreo. Com o cabo em 7.1, uma captura em 2 canais recebe o som cerca de 13 dB mais baixo. Com o cabo em estéreo, os canais 3 a 8 chegam vazios.
- **Duas saídas:** `stream` recebe a mistura em estéreo. `monitor` recebe a mistura ou o som para fones (`SourceFeed::write_split`).
- **Fones:** cada um dos sete canais com direção passa por dois filtros de 192 amostras, um por orelha. O de graves vai igual às duas. Usa cerca de 1,4% de um núcleo por programa.
- **Filtros:** medições KEMAR do MIT, em `crates/engine/assets`, com a origem e as mudanças descritas ao lado. Somam até 0,4 ms de atraso.
- **Quando age:** canal ligado, saída em uso marcada como fone e programa que já tocou algo além dos dois canais frontais. A troca é gradual, em 20 ms.
- **Fone ou caixa:** vale `MixerState::headphones` para a saída; sem escolha, o tipo que o Windows informa (`AudioDevice::headphones`).
- `AudioDevice::channels` é o formato configurado no Windows. A tela o usa para avisar que o cabo está em estéreo.

O teste `soak` mede o efeito num dispositivo real quando a entrada está em 7.1.

## Voz e teste do microfone

- A redução de ruído tem três tipos, em `crates/engine/src/noise`: `light` (RNNoise, 10 ms de atraso), `advanced` (DPDFNet2, 50 ms) e `nvidia` (70 ms, na placa de vídeo). O tipo fica em `MicrophoneProcessing::suppression_model`.
- O modelo avançado vai dentro do executável e só é aberto quando alguém o escolhe, fora da linha do microfone. Até a voz dele ficar pronta, o leve segura.
- O filtro da NVIDIA é o Audio Effects SDK, que o usuário instala à parte. `noise/nvidia` procura a pasta em `NVAFX_SDK_DIR` e no lugar padrão, e abre a DLL só quando o tipo é escolhido. Sem o componente, ou se ele falhar, o leve segura e `EngineStatus::nvidia_filter` diz o motivo.
- **Pausa:** dez segundos depois do último ouvinte, qualquer tipo passa para o leve, e o modelo escolhido é fechado. Conta como ouvinte (`wasapi/listeners.rs`) outro programa que grave de qualquer entrada, menos do microfone físico, ou que use o cabo da live ou o do microfone tratado. Também conta ouvir o próprio microfone ou estar com a tela de ajustes aberta. Na dúvida, não pausa. A voz nunca sai sem tratamento.
- Os três devolvem a voz limpa. A força decide quanto do som original volta: `resto = (1 - força)²`.
- O teste grava até 8 s do microfone **cru** e toca em repetição, passando pelos ajustes atuais. A gravação fica só na memória e some ao trocar de microfone ou fechar o app.
- A gravação toca só na mixagem `monitor`, mesmo com o microfone mudo nas caixas. A voz ao vivo segue normal para a live e para as chamadas.
- `TestDeck` (`crates/engine/src/microphone_test.rs`) roda na linha do microfone. O teste não faz parte do `MixerState` nem da API local: a tela usa `get_microphone_test` e `control_microphone_test`.
- Um teste esquecido para sozinho depois de 2 minutos.

## Entrada de chamadas

O Windows devolve silêncio na captura por programa quando o som é marcado como comunicação, como nas chamadas do Teams. A captura do dispositivo inteiro não tem esse limite.

- O papel `calls` é um cabo só para esses programas. `capture::run_device` grava o que ele toca.
- A soma entra no mixer como um programa de nome reservado, `calls`, com volume, canal e barra próprios. Na primeira escolha, vai para o canal `chat`.
- Todos os programas nesse cabo viram uma fonte só.
- O papel falha, com explicação, se o dispositivo já for um dos outros do mixer: capturar o que o próprio motor toca poria o som em círculo.

## Equalizador

- São 31 faixas por canal, de 20 Hz a 20 kHz, com até 12 dB para cima ou para baixo. As regras ficam em `crates/core/src/equalizer.rs`, os ajustes prontos em `equalizer_presets.rs`, ao lado, e o filtro em `crates/engine/src/dsp/equalizer.rs`.
- Os ajustes prontos são escritos em dez pontos, um por oitava, e as faixas do meio saem deles. Dez ganhos também valem no estado salvo e na API: era o formato até a 0.3.0.
- Faixas vizinhas se somam. `Tuning` desconta essa soma, fora da linha de áudio, para o som seguir a curva desenhada.
- O canal guarda as faixas e o ajuste de origem. Mexer numa faixa à mão deixa o ajuste vazio (`preset: null`).
- O som inteiro baixa o tanto da faixa mais reforçada, para o reforço não distorcer. Por isso um ajuste forte soa um pouco mais baixo.
- No silêncio, `dsp::tail` zera a memória dos filtros do equalizador e do nivelador. Sem isso, ela encolhe até números que o processador calcula dezenas de vezes mais devagar.
- A troca de ajuste é gradual, para não estalar. Com tudo em zero, o som passa intocado.

## Trocar de caixa ou fone

- Cada saída lembra o próprio volume geral, em `MixerState::monitor_volumes`. Na primeira vez, uma saída começa em 40% ou menos. Os canais são iguais em todas.
- O volume da saída nova só vale quando o som já saiu da anterior (`Routing::start_monitor`).
- O som sempre começa do silêncio e sobe em 1,5 s, inclusive quando o aparelho reconecta.

## No mixer do Windows

Só a saída que o usuário ouve aparece. Os cabos e a captura dos programas entram numa sessão escondida, criada em `crates/engine/src/wasapi/hidden_session.rs` nos cinco dispositivos do mixer. Se um programa tocar em outro dispositivo, a captura ainda cria uma linha lá.

## O vigia

É o programa que o atalho e o início automático abrem. `telstar-guardian` fica ao lado de `telstar`. O laço é o mesmo nos dois sistemas (`crates/guardian/src/runtime.rs`).

- Na partida, se a saída padrão for o cabo sem o motor no ar, devolve o som às caixas.
- Abre o app e só passa a saída padrão para o cabo quando `/v1/health` responde `audible: true`.
- Se o app cair, travar ou for encerrado, **primeiro baixa o volume das caixas** para `MixerState::fallback_gain()` e só depois as torna a saída padrão. Uma queda nunca vira som a todo volume.
- Quando o motor volta, passa a saída para o cabo e só então devolve às caixas o volume que elas tinham.
- Reabre o app depois de uma queda, com espera crescente. Saída normal (código 0) encerra o vigia.
- Um volume diferente do que o vigia deixou só conta como escolha do usuário depois de 3 s estável. Um aparelho que reconecta informa valores passageiros.
- Só mexe na saída padrão com `behavior.manageDefaultDevice` ligado e `sink` e `monitor` escolhidos.
- Ao ligar a troca, assume a partir de qualquer saída, inclusive a de outro mixer. Depois disso, uma saída escolhida no sistema é respeitada, até a troca ser desligada e ligada de novo.

| Sistema | Estado | Registro |
|---|---|---|
| Windows | `%APPDATA%\dev.ishtarsink.telstar\state.json` | `%LOCALAPPDATA%\dev.ishtarsink.telstar\logs` |
| Linux | `~/.config/dev.ishtarsink.telstar/state.json` | `~/.local/share/dev.ishtarsink.telstar/logs` |
