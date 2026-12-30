import { act, render, screen } from '@testing-library/react';

import { createDemoBackend } from '../../demo/demo-backend';
import type { MixerBackend } from '../../shared/backend';
import type { LevelFeedback } from '../../shared/contract';
import { FADE_MS, VISIBLE_MS } from './use-volume-overlay';
import { VolumeOverlay } from './volume-overlay';

const FEEDBACK: LevelFeedback = {
  target: 'chat',
  label: 'Chat',
  color: '#38bdf8',
  mixes: ['monitor'],
  volume: 0.45,
  muted: false,
};

async function renderOverlay() {
  let emit: (feedback: LevelFeedback) => void = () => {};
  const hideVolumeOverlay = vi.fn(async () => {});
  const backend: MixerBackend = {
    ...createDemoBackend(),
    hideVolumeOverlay,
    onLevelFeedback: async (listener) => {
      emit = listener;
      return () => {};
    },
  };
  const { container } = render(<VolumeOverlay backend={backend} />);
  await act(async () => {});
  return { container, hideVolumeOverlay, show: (feedback: LevelFeedback) => act(() => emit(feedback)) };
}

const advance = (ms: number) => act(() => vi.advanceTimersByTime(ms));

describe('VolumeOverlay', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it('fora do modo streamer, não mostra mixagens', async () => {
    const { container, show } = await renderOverlay();
    show(FEEDBACK);
    expect(container.querySelectorAll('svg')).toHaveLength(2);
    show({ ...FEEDBACK, mixes: [] });
    expect(container.querySelector('svg')).toBeNull();
  });

  it('mostra, esmaece depois de 1,5 s e só então pede para esconder', async () => {
    const { container, hideVolumeOverlay, show } = await renderOverlay();
    show(FEEDBACK);
    expect(screen.getByText('45%')).toBeVisible();

    advance(VISIBLE_MS - 1);
    expect(container.querySelector('[data-fading]')).toBeNull();
    advance(1);
    expect(container.querySelector('[data-fading]')).not.toBeNull();
    expect(hideVolumeOverlay).not.toHaveBeenCalled();
    advance(FADE_MS);
    expect(hideVolumeOverlay).toHaveBeenCalledOnce();
    expect(container).toBeEmptyDOMElement();
  });

  it('uma mudança nova recomeça a contagem, até no meio do esmaecer', async () => {
    const { container, hideVolumeOverlay, show } = await renderOverlay();
    show(FEEDBACK);
    advance(VISIBLE_MS + FADE_MS - 1);
    show({ ...FEEDBACK, muted: true });
    expect(container.querySelector('[data-fading]')).toBeNull();
    expect(screen.getByText('Mudo')).toBeVisible();
    advance(VISIBLE_MS);
    expect(hideVolumeOverlay).not.toHaveBeenCalled();
    advance(FADE_MS);
    expect(hideVolumeOverlay).toHaveBeenCalledOnce();
  });
});
