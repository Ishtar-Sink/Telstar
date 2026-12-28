import { createContext, useCallback, useContext, useState, type ReactNode } from 'react';

import type { MixerBackend } from '../../shared/backend';
import { usePolling } from '../../shared/hooks/use-polling';
import { MeterPainter } from './meter-painter';

const FRAME_MS = 33;

const MeterContext = createContext<MeterPainter | null>(null);

export function MeterProvider({ backend, children }: { backend: MixerBackend; children: ReactNode }) {
  const [painter] = useState(() => new MeterPainter());
  usePolling(
    useCallback(async () => painter.paint(await backend.getMeters()), [backend, painter]),
    FRAME_MS,
  );
  return <MeterContext value={painter}>{children}</MeterContext>;
}

export function useMeterPainter(): MeterPainter {
  const painter = useContext(MeterContext);
  if (!painter) throw new Error('useMeterPainter precisa do MeterProvider');
  return painter;
}
