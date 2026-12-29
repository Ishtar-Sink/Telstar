# Instalação

## Cabos virtuais

O Telstar usa cabos virtuais da [VB-Audio](https://vb-audio.com/Cable/) para receber e entregar áudio a outros programas. Eles são instalados à parte. Reinicie o Windows depois de instalá-los.

| Cabo | Uso no Telstar | Preço |
|---|---|---|
| VB-CABLE | Recebe o som dos programas. Obrigatório | Gratuito |
| VB-CABLE A | Leva a mixagem Live ao OBS | Pago, vendido com o B |
| VB-CABLE B | Leva o microfone tratado a outros programas ou recebe chamadas | Pago, vendido com o A |

O Hi-Fi Cable, gratuito, pode substituir o VB-CABLE A.

## Telstar

1. Baixe o `Telstar-<versão>-instalador.exe` da página de [versões](https://github.com/Ishtar-Sink/Telstar/releases).
2. Execute o arquivo. A instalação vale para o usuário atual e não pede administrador.
3. O instalador não é assinado. Se o Windows exibir "O Windows protegeu o computador", clique em **Mais informações** e em **Executar assim mesmo**.

O `SHA256SUMS.txt`, na mesma página, permite conferir a integridade do arquivo.

## Primeira configuração

1. Abra **Configurações › Dispositivos** e clique em **Selecionar cabos automaticamente**.
2. Em **Caixas ou fone**, selecione a saída em que você ouve. Em **Microfone**, selecione a entrada física.
3. Abaixe o volume da saída física.
4. Em **Configurações › Sistema**, ative **Usar o Telstar como saída padrão**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="imagens/dispositivos-escuro.png">
  <img src="imagens/dispositivos-claro.png" alt="Configurações de dispositivos: saída, microfone e cabos virtuais" width="620">
</picture>

Cada dispositivo só pode ter uma função. O estado ao lado do nome indica se ele está **Ativo**, **Não configurado** ou **Com falha**.

## Outros programas

| Programa | Configuração |
|---|---|
| OBS | Captura de entrada de áudio: **CABLE-A Output** |
| Discord e jogos | Microfone: **CABLE-B Output** |
| Teams | Ver [Chamadas](chamadas.md) |

No OBS, desative as demais fontes de áudio do computador e do microfone. A mixagem Live já contém os dois, e o som sairia duplicado.

## Atualizar

Execute o novo instalador, mesmo com o Telstar aberto. As configurações são mantidas. Quando as notas da versão indicarem mudança no plugin, atualize também o [Stream Dock](stream-dock.md).

## Remover

Desinstale em **Configurações do Windows › Aplicativos**. O Telstar encerra e devolve o som à saída física antes da remoção. Os cabos da VB-Audio são removidos separadamente.
