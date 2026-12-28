import { Button, Callout } from '@ishtar-sink/vega';
import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

import styles from './setup-banner.module.css';
import { PAID_CABLES, type SetupProgress } from './setup-progress';

const CABLES_ADDRESS = 'vb-audio.com/Cable';
const PAID_CABLES_HINT = 'O A+B é pago, a partir de 5 €. Para a live, o Hi-Fi Cable gratuito também serve.';

interface SetupBannerProps {
  progress: SetupProgress;
  onOpenDevices: () => void;
}

/** Primeira abertura: diz o que falta e leva ao lugar de resolver. */
export function SetupBanner({ progress, onOpenDevices }: SetupBannerProps) {
  const { missingCables, missingRoles } = progress;
  const needsCables = missingCables.length > 0;

  return (
    <Callout
      tone="info"
      title={needsCables ? 'Faltam os cabos de som virtuais' : 'Falta escolher por onde o som passa'}
      action={
        <div className={styles.actions}>
          {needsCables ? <CopyAddress /> : null}
          <Button variant="primary" onClick={onOpenDevices}>
            Abrir Dispositivos
          </Button>
        </div>
      }
    >
      <p className={styles.text}>
        {needsCables ? (
          <>
            Instale {missingCables.join(' e ')}, de <strong>{CABLES_ADDRESS}</strong>, e reinicie o
            Windows. {missingCables.includes(PAID_CABLES) ? PAID_CABLES_HINT : null}
          </>
        ) : (
          <>Escolha: {missingRoles.join(', ')}.</>
        )}
      </p>
    </Callout>
  );
}

/** O app não abre o navegador: copiar o endereço evita pedir mais uma permissão. */
function CopyAddress() {
  const [isCopied, setCopied] = useState(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(`https://${CABLES_ADDRESS}`);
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
