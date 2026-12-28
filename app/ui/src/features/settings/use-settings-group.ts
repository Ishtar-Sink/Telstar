import { useMixerActions } from '../../shared/backend-context';
import type { Command } from '../../shared/contract';
import { useOptimisticValue } from '../../shared/hooks/use-optimistic-value';

/**
 * Grupo de configurações que o motor recebe inteiro. As mudanças partem do valor mais recente,
 * então duas seguidas não desfazem uma à outra.
 */
export function useSettingsGroup<T extends object>(external: T, toCommand: (settings: T) => Command) {
  const { execute } = useMixerActions();
  const group = useOptimisticValue(external, (settings) => execute(toCommand(settings)));
  return {
    settings: group.value,
    update: (change: Partial<T>) => group.change({ ...group.latest(), ...change }),
  };
}
