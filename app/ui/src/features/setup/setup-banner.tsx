import { Button, Callout } from '@ishtar-sink/vega';

import { CopyAddress } from '../../shared/ui/copy-address';
import styles from './setup-banner.module.css';
import { PAID_CABLES, type SetupProgress } from './setup-progress';

const CABLES_ADDRESS = 'vb-audio.com/Cable';
const PAID_CABLES_HINT =
  'O A+B é pago, a partir de 5 €. Para a live, o Hi-Fi Cable gratuito também serve. Se você não ' +
  'transmite, desligue o Modo streamer: esse cabo deixa de ser necessário.';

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
      title={needsCables ? 'Cabos virtuais não instalados' : 'Dispositivos não configurados'}
      action={
        <div className={styles.actions}>
          {needsCables ? <CopyAddress address={CABLES_ADDRESS} /> : null}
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
          <>Selecione: {missingRoles.join(', ')}.</>
        )}
      </p>
    </Callout>
  );
}
