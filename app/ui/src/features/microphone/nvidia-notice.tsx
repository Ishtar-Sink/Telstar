import { Callout } from '@ishtar-sink/vega';

import type { OptionalFilter } from '../../shared/contract';
import { CopyAddress } from '../../shared/ui/copy-address';

const SDK_ADDRESS = 'www.nvidia.com/en-us/geforce/broadcasting/broadcast-sdk/resources/';

/** Explica por que o filtro escolhido não está em uso. */
export function NvidiaNotice({ filter }: { filter: OptionalFilter }) {
  if (filter === 'installed') return null;
  if (filter === 'failed') {
    return (
      <Callout tone="danger" title="O filtro da NVIDIA não abriu">
        A redução Leve está em uso. O filtro exige uma placa RTX, driver atualizado e o componente da
        mesma série da placa.
      </Callout>
    );
  }
  return (
    <Callout
      tone="info"
      title="Componente da NVIDIA não instalado"
      action={<CopyAddress address={SDK_ADDRESS} />}
    >
      A redução Leve fica em uso até a instalação. Baixe o Audio Effects SDK da série da sua placa RTX
      na página da NVIDIA. Não é preciso reiniciar.
    </Callout>
  );
}
