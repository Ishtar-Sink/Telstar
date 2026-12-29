import { Button } from '@ishtar-sink/vega';
import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

/** O app não abre o navegador: copiar o endereço evita pedir mais uma permissão. */
export function CopyAddress({ address }: { address: string }) {
  const [isCopied, setCopied] = useState(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(`https://${address}`);
      setCopied(true);
    } catch {
      // Sem acesso à área de transferência, o endereço continua no texto ao lado.
    }
  }

  return (
    <Button icon={isCopied ? <Check size={16} /> : <Copy size={16} />} onClick={() => void copy()}>
      {isCopied ? 'Endereço copiado' : 'Copiar endereço'}
    </Button>
  );
}
