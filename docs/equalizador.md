# Equalizador e nivelamento

Os dois ajustes pertencem ao canal e valem para as mixagens Você e Live. A mesma tela tem o [Surround em fones](surround.md), que só age em Você. Para abri-los, clique no botão com o nome do ajuste atual, na faixa do canal.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/equalizador-escuro.png">
  <img src="imagens/equalizador-claro.png" alt="Equalizador do canal Mídia com o ajuste Synthwave">
</picture>

## Equalizador

São 31 faixas, de 20 Hz a 20 kHz, com ganho de -12 a +12 dB. As mudanças são aplicadas imediatamente.

- **Zerar** volta ao ajuste Plano.
- **Salvar…** guarda a curva atual, que passa a aparecer em todos os canais.

Para o som não distorcer, o nível do canal baixa conforme a faixa de maior reforço. Um ajuste com reforço alto soa um pouco mais baixo.

### Ajustes prontos

| Categoria | Ajustes |
|---|---|
| Geral | Plano, Mais graves, Menos graves, Mais agudos, Agudos suaves, Volume baixo, Caixas pequenas, Noturno |
| Jogos | Passos, Competitivo, Tiros suaves, Imersivo, RPG e aventura, Terror, Corrida |
| Música | Pop, Rock, Metal, Indie, Eletrônica, Synthwave, Hip-hop e trap, Funk, R&B e soul, Samba e pagode, MPB e bossa, Forró e piseiro, Reggae, Gospel, Jazz e blues, Clássica, Acústico, Lo-fi, Show ao vivo |
| Filmes e vídeos | Filmes, Filmes de ação, Séries, Diálogo claro, Anime, Documentário, Vídeos online, Podcast, Aulas e reuniões, Esportes |
| Microfone | Voz clara, Voz encorpada, Locução, Menos abafada, Menos chiado no S, Microfone de headset, Rádio |

## Nivelar volume

Reduz a diferença entre trechos baixos e altos de cada programa. Em 50%, a diferença cai pela metade. Em 100%, tudo fica próximo do mesmo nível. Em 0%, o som não é alterado.

Cada programa é medido separadamente, então um programa alto não reduz outro no mesmo canal. O nivelamento não acrescenta atraso.

O método de medida e os tempos de resposta estão em [Arquitetura](arquitetura.md#nivelador-de-volume).
