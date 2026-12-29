import { useMixerActions } from '../../shared/backend-context';
import type { Channel } from '../../shared/contract';
import { percent } from '../../shared/format';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';
import { RangeSetting } from '../../shared/ui/range-setting';

/** Aproxima a fala baixa da música alta em cada programa do canal. */
export function LevelingSetting({ channel }: { channel: Channel }) {
  const { execute } = useMixerActions();
  const strength = useOptimisticValue(channel.leveling, (next) =>
    execute({ type: 'setLeveling', channel: channel.id, strength: next }),
  );

  return (
    <RangeSetting
      label="Nivelar volume"
      help="Reduz a diferença de volume entre trechos baixos e altos de cada programa. Em 50%, ela cai pela metade; em 100%, tudo fica próximo do mesmo nível."
      min={0}
      max={1}
      step={0.01}
      format={(value) => (value === 0 ? 'Desligado' : percent(value))}
      value={strength.value}
      onChange={strength.change}
    />
  );
}
