# Surround em fones

Reproduz em fones a direção dos sons de jogos e filmes que tocam em 5.1 ou 7.1. O som de trás, dos lados e do centro chega às duas orelhas com a diferença de tempo e de timbre que teria numa sala com oito caixas.

## O que é necessário

| Requisito | Motivo |
|---|---|
| Programa que toca em 5.1 ou 7.1 | A direção vem dos canais dele. Som em estéreo não tem essa informação e passa sem mudança |
| Ouvir por fone | Em caixas, cada orelha ouve os dois lados e o efeito se perde |
| Cabo dos programas em 7.1 | Em estéreo, o Windows junta os canais antes de o Telstar recebê-los |

## Configurar o cabo

1. Pressione **Win + R**, digite `mmsys.cpl` e confirme.
2. Na aba **Reprodução**, selecione o cabo de **Som dos programas**, normalmente **CABLE Input**.
3. Clique em **Configurar**, escolha **7.1 Surround** e avance até concluir.
4. Reinicie o jogo. A maioria só lê o formato da saída ao abrir.

Altere só esse cabo. O da Live, o do microfone e a saída física continuam em estéreo.

Programas em estéreo mantêm o volume normal com o cabo em 7.1. **Isso vale da versão 0.10.0 em diante:** nas anteriores, eles tocam bem mais baixo.

## Ligar no Telstar

1. Abra a tela do equalizador do canal, como **Jogo**.
2. Ative **Surround em fones**. Um aviso aparece se o cabo estiver em estéreo ou se a saída atual não for fone.

O Telstar usa a informação do Windows para saber se a saída é fone. Se ela estiver errada, corrija em **Configurações › Dispositivos › Ouço por fone**. A escolha é guardada para cada saída, então alternar entre caixas e fone não exige novo ajuste.

## Configurar o jogo

- Selecione **7.1**, **5.1** ou **Home theater** na saída de áudio do jogo, se houver a opção.
- Desative o áudio 3D para fones do próprio jogo, que pode aparecer como HRTF, Dolby Atmos for Headphones ou Windows Sonic. Dois processamentos em sequência prejudicam a direção.
- Se o jogo só tem estéreo com HRTF, use o dele e deixe o surround do Telstar desligado.

## Limites

- A Live e as caixas recebem todos os canais misturados em estéreo, sem o efeito.
- O processamento usa medições de uma cabeça padrão. A precisão varia de pessoa para pessoa, principalmente entre frente e trás.
- O efeito só entra depois que o programa toca algo fora dos dois canais frontais.

As medições são de Bill Gardner e Keith Martin, do [MIT Media Lab](https://sound.media.mit.edu/resources/KEMAR.html).
