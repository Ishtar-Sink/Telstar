# Respostas de cabeça do surround

`surround-hrir.f32` guarda como cada alto-falante de um sistema 7.1 chega às duas orelhas. São oito filtros de 192 amostras, em `f32` little-endian e 48 kHz, na ordem frente (0°), frontal (30°), lateral (90°) e traseiro (150°), cada um com a orelha próxima e a distante.

Os dados vêm das medições do MIT Media Lab com a cabeça artificial KEMAR, no conjunto `diffuse`. O uso é livre, desde que os autores sejam citados:

> Bill Gardner e Keith Martin, *HRTF Measurements of a KEMAR Dummy-Head Microphone*, MIT Media Lab, 1994. <https://sound.media.mit.edu/resources/KEMAR.html>

Mudanças feitas aqui: conversão de 44,1 para 48 kHz, ajuste de volume e troca da faixa abaixo de 300 Hz por ganho plano com o mesmo atraso, porque o alto-falante da medição quase não reproduz graves.
