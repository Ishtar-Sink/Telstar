import { ColorField, type ColorFieldProps } from '@ishtar-sink/vega';
import type { SyntheticEvent } from 'react';

const stop = (event: SyntheticEvent) => event.stopPropagation();

/**
 * O seletor de cor abre um diálogo dentro de outro. O React leva o Esc e o `cancel` do
 * seletor até o diálogo de fora; sem esta barreira, os dois fechariam juntos.
 * O espalhamento contorna os tipos do React, que só aceitam `onCancel` no próprio diálogo.
 */
const DIALOG_BARRIER = { onKeyDown: stop, onCancel: stop };

export function ColorSetting(props: ColorFieldProps) {
  return (
    <div {...DIALOG_BARRIER}>
      <ColorField {...props} />
    </div>
  );
}
