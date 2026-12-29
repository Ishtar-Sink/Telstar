import { useCallback, useEffect, useMemo, useState } from 'react';

import type { MixerBackend } from '../../shared/backend';
import type { MixerActions } from '../../shared/backend-context';
import type {
  AudioApplication,
  AudioDevice,
  EngineStatus,
  EqualizerPreset,
  MixerState,
} from '../../shared/contract';
import { useMixerState } from '../../shared/hooks/use-mixer-state';
import { usePolling } from '../../shared/hooks/use-polling';

const POLL_MS = 1000;
const ERROR_VISIBLE_MS = 5000;

export interface Mixer {
  state: MixerState | null;
  devices: AudioDevice[] | null;
  applications: AudioApplication[];
  /** Os prontos e os do usuário. */
  presets: EqualizerPreset[];
  status: EngineStatus | null;
  error: string | null;
  actions: MixerActions;
  refreshDevices: () => void;
}

/** Evita redesenhar a tela a cada consulta quando nada mudou. */
function keepIfEqual<T>(next: T): (current: T) => T {
  return (current) => (JSON.stringify(current) === JSON.stringify(next) ? current : next);
}

function describeError(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason);
}

export function useMixer(backend: MixerBackend): Mixer {
  const state = useMixerState(backend);
  const [devices, setDevices] = useState<AudioDevice[] | null>(null);
  const [builtInPresets, setBuiltInPresets] = useState<EqualizerPreset[]>([]);
  const [applications, setApplications] = useState<AudioApplication[]>([]);
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [error, setError] = useState<{ message: string } | null>(null);

  const refreshDevices = useCallback(() => {
    backend.getDevices().then(
      (next) => setDevices(keepIfEqual<AudioDevice[] | null>(next)),
      (reason) => setError({ message: `Não foi possível listar os dispositivos: ${describeError(reason)}` }),
    );
  }, [backend]);

  useEffect(() => {
    refreshDevices();
    // Quem instala um cabo ou pluga um fone volta para esta janela em seguida.
    window.addEventListener('focus', refreshDevices);
    return () => window.removeEventListener('focus', refreshDevices);
  }, [refreshDevices]);

  useEffect(() => {
    backend.getEqualizerPresets().then(setBuiltInPresets, (reason) =>
      setError({ message: `Não foi possível listar os ajustes: ${describeError(reason)}` }),
    );
  }, [backend]);
  const ownPresets = state?.equalizerPresets;
  const presets = useMemo(
    () => [...builtInPresets, ...(ownPresets ?? [])],
    [builtInPresets, ownPresets],
  );

  usePolling(
    useCallback(async () => {
      const [nextApplications, nextStatus] = await Promise.all([
        backend.getApplications(),
        backend.getStatus(),
      ]);
      setApplications(keepIfEqual(nextApplications));
      setStatus(keepIfEqual<EngineStatus | null>(nextStatus));
    }, [backend]),
    POLL_MS,
  );

  useEffect(() => {
    if (!error) return;
    const timer = window.setTimeout(() => setError(null), ERROR_VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [error]);

  const actions = useMemo<MixerActions>(
    () => ({
      backend,
      async execute(command) {
        try {
          await backend.execute(command);
        } catch (reason) {
          setError({ message: `Alteração não aplicada: ${describeError(reason)}` });
        }
      },
    }),
    [backend],
  );

  return {
    state,
    devices,
    applications,
    presets,
    status,
    error: error?.message ?? null,
    actions,
    refreshDevices,
  };
}
