import { Callout, Switch } from '@ishtar-sink/vega';

import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import styles from './surround-setting.module.css';
import type { SurroundBlocker } from './surround-output';

const HELP =
  'Reproduz a direção dos sons de programas em 5.1 ou 7.1. ' +
  'Não altera programas em estéreo nem o som da Live.';

interface SurroundSettingProps {
  channel: Channel;
  blocker: SurroundBlocker | null;
}

/** Som em volta do usuário, para jogos e filmes que tocam em 5.1 ou 7.1. */
export function SurroundSetting({ channel, blocker }: SurroundSettingProps) {
  const { execute } = useMixerActions();

  return (
    <div className={styles.root}>
      <Switch
        label="Surround em fones"
        help={HELP}
        checked={channel.surround}
        onCheckedChange={(enabled) =>
          void execute({ type: 'setSurround', channel: channel.id, enabled })
        }
      />
      {channel.surround && blocker ? <BlockerNotice blocker={blocker} /> : null}
    </div>
  );
}

function BlockerNotice({ blocker }: { blocker: SurroundBlocker }) {
  if (blocker.reason === 'speakers') {
    return (
      <Callout tone="info" title="Sem efeito na saída atual">
        “{blocker.device}” não está marcado como fone. Se for um, ligue “Ouço por fone” em
        Configurações › Dispositivos.
      </Callout>
    );
  }
  return (
    <Callout tone="warning" title={`${blocker.device} está em estéreo`}>
      Pressione Win + R e abra <code>mmsys.cpl</code>. Em Reprodução, selecione “{blocker.device}”,
      clique em Configurar e escolha 7.1 Surround. Depois, reinicie o jogo.
    </Callout>
  );
}
