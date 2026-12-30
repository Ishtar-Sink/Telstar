# Microfone

O microfone tratado sai na mixagem Live, com o [modo streamer](mixer.md#modo-streamer) ligado, e em um cabo próprio para Discord e jogos, se configurado. Os ajustes ficam em **Configurações › Microfone**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/microfone-escuro.png">
  <img src="imagens/microfone-claro.png" alt="Configurações do microfone: redução de ruído, limiar e teste" width="620">
</picture>

## Redução de ruído

| Tipo | Limpeza | Uso de um núcleo | Memória | Atraso |
|---|---|---|---|---|
| Leve | Básica | Cerca de 1% | 13 MB | 10 ms |
| NVIDIA | Intermediária | Cerca de 2%, mais a placa de vídeo | 380 MB, mais 180 MB da placa | 70 ms |
| Avançada | A maior | Cerca de 31% | 49 MB | 50 ms |

Valores medidos em um i7-9700KF com uma RTX 5070.

**Intensidade** define quanto do ruído é removido. Valores altos podem abafar ou cortar a voz.

Dez segundos depois que o último programa para de usar o microfone, o Telstar passa para a redução Leve. O tipo escolhido volta quando um programa abre o microfone.

### Componente da NVIDIA

O tipo NVIDIA exige uma placa RTX e o **Audio Effects SDK**, instalado à parte:

1. Baixe o componente da série da sua placa na [página da NVIDIA](https://www.nvidia.com/en-us/geforce/broadcasting/broadcast-sdk/resources/) e instale.
2. Em **Configurações › Microfone**, selecione **NVIDIA**.

O programa NVIDIA Broadcast não é usado. A primeira abertura pode levar cerca de meio minuto. Até lá, ou se o componente falhar, a redução Leve fica em uso.

## Silêncio entre falas

Fecha o microfone quando a voz fica abaixo do **Limiar de abertura** (noise gate). Ajuste o limiar para um nível acima do ruído de fundo e abaixo da voz. A barra **Nível da voz** mostra o nível atual e o ponto de abertura.

## Teste do microfone

**Gravar** registra até 8 segundos e reproduz em repetição na sua saída. Durante a reprodução, alterne entre **Tratado** e **Original** e mude os ajustes para comparar.

A gravação fica só na memória e é descartada ao fechar o app ou trocar de microfone.
