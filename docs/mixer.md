# Mixer

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/mixer-escuro.png">
  <img src="imagens/mixer-claro.png" alt="Tela do mixer com o volume Live do canal Chat bloqueado">
</picture>

## Mixagens

Cada canal tem dois volumes:

- **Você:** o que toca na sua saída física.
- **Live:** o que vai para a transmissão.

Volume, mudo e bloqueio são independentes entre as duas. O canal **Geral** é aplicado sobre a soma dos canais.

O volume final de um programa é o produto de três controles: programa × canal × Geral. O Telstar guarda um volume Geral para cada saída física. Uma saída nova começa em 40% ou menos.

Um duplo clique restaura o controle: 70% para canais e Geral, 100% para programas.

## Modo streamer

A chave **Modo streamer**, no alto da janela, liga e desliga a mixagem Live. Vem ligada.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/mixer-simples-escuro.png">
  <img src="imagens/mixer-simples-claro.png" alt="Tela do mixer com o modo streamer desligado e um volume por canal">
</picture>

Desligada:

- cada canal fica com um volume só, o do que você ouve;
- o volume do microfone é o da voz enviada ao Discord e aos jogos, e o retorno da sua voz não toca;
- o cabo **Som da live** deixa de ser usado e pode ter outra função.

O OBS fica sem som do Telstar enquanto o modo estiver desligado. Os volumes da Live são guardados e voltam ao religar.

## Canais

A instalação inicial traz Jogo, Chat, Mídia, Auxiliar, Sistema e Microfone. O canal Sistema recebe os sons do Windows e começa mudo na Live. O retorno do microfone começa mudo em Você.

Use **Adicionar canal** para criar um canal. O menu **…** de cada canal permite:

- mudar nome e cor;
- mover para a esquerda ou para a direita;
- bloquear os dois volumes;
- abrir o nivelamento;
- definir o canal padrão, que recebe os programas novos;
- remover o canal. Os programas dele vão para o canal padrão.

O microfone não pode ser removido nem definido como padrão. O canal padrão só pode ser removido depois que outro assumir essa função.

## Programas

Arraste um programa para outro canal ou clique nele e escolha o destino. O mesmo menu permite renomeá-lo. A escolha fica salva para as próximas execuções.

## Bloqueio de volume

Clique com o botão direito em um controle e selecione **Bloquear volume**. O bloqueio vale só para aquele controle, em Você ou na Live, e impede mudanças pela tela, pelo Stream Dock e pela API.

O mudo e o volume dos programas continuam disponíveis. Trocar a saída física ainda aplica o volume Geral salvo para ela.

## Painel de volumes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/painel-escuro.png">
  <img src="imagens/painel-claro.png" alt="Painel de volumes com o Geral, os canais e os programas" width="300">
</picture>

| Ação no ícone ao lado do relógio | Resultado |
|---|---|
| Um clique | Abre ou fecha o painel |
| Dois cliques | Abre o mixer |
| Botão direito | Abre o menu, com a opção de sair |

No painel, Geral e canais alteram só a mixagem **Você**. O volume de um programa vale para as duas mixagens.

O Telstar continua funcionando com a janela fechada. Para encerrá-lo, use **Sair e restaurar a saída de áudio** no menu do ícone.

## Avisos na tela

Em **Configurações › Avisos na tela**:

- **Volume:** aparece ao mudar um nível pelo Stream Dock ou pela API. Posição e cor são configuráveis.
- **Microfone mudo:** ícone visível enquanto o microfone estiver mudo.
- **Som ao silenciar:** toca só na sua saída, fora da Live.

## Saída padrão e recuperação

Com **Usar o Telstar como saída padrão** ativado, um processo auxiliar acompanha o app. Se o app fechar ou falhar, ele reduz o volume da saída física e só então devolve o som a ela.

O valor máximo desse volume fica em **Configurações › Sistema › Limite de volume ao restaurar a saída**.
