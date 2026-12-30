# Chamadas

O Windows não entrega a outros programas o som marcado como chamada, como o do Microsoft Teams. O programa aparece no mixer, mas a voz não toca. A **Entrada de chamadas** resolve isso com um cabo dedicado.

Use esta configuração só para programas que ficam sem som no mixer. O programa precisa permitir a escolha do alto-falante.

## Configurar o Teams

O caminho depende do [modo streamer](mixer.md#modo-streamer).

### Com o modo streamer desligado

1. No Telstar, em **Configurações › Dispositivos › Configuração dos cabos**, selecione **CABLE-A Input** em **Microfone tratado** e **CABLE-B Input** em **Entrada de chamadas**.
2. No Teams, selecione **CABLE-B Input** como alto-falante e **CABLE-A Output** como microfone.
3. Nos programas que usavam **CABLE-B Output** como microfone, selecione **CABLE-A Output**.

A chamada recebe só a sua voz.

> Ao religar o modo streamer, o **CABLE-A** volta a ser pedido também pela Live. Siga então os passos abaixo.

### Com o modo streamer ligado

1. No Telstar, em **Configurações › Dispositivos › Configuração dos cabos**, deixe **Microfone tratado** em **Nenhum**.
2. Em **Entrada de chamadas**, selecione **CABLE-B Input**.
3. Nas configurações de áudio do Teams, selecione **CABLE-B Input** como alto-falante e **CABLE-A Output** como microfone.
4. Nos programas que usavam **CABLE-B Output** como microfone, selecione **CABLE-A Output**.
5. No mixer, silencie na **Live** o canal das chamadas.

> **Atenção:** o microfone do Teams passa a receber toda a mixagem Live. Sem o passo 5, os participantes ouvem a própria voz de volta. O que mais estiver ativo na Live também vai para a chamada.

## Uso

O som aparece no mixer como **Chamadas**, no canal Chat, com volume e mudo próprios. Pode ser movido para outro canal. Todos os programas ligados a esse cabo dividem o mesmo volume.
