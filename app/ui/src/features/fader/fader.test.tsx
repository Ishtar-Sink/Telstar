import { act, fireEvent, render, screen } from '@testing-library/react';

import { createDemoBackend } from '../../demo/demo-backend';
import { MeterProvider } from '../meters/meter-context';
import { Fader } from './fader';

const backend = createDemoBackend();

function renderFader(volume = 0.5, onVolumeChange = vi.fn(async (_volume: number) => {})) {
  const ui = (current: number) => (
    <MeterProvider backend={backend}>
      <Fader
        label="Chat para você"
        target="chat"
        mix="monitor"
        volume={current}
        muted={false}
        onVolumeChange={onVolumeChange}
      />
    </MeterProvider>
  );
  const { rerender } = render(ui(volume));
  const slider = screen.getByRole('slider', { name: 'Chat para você' });
  slider.getBoundingClientRect = () => new DOMRect(0, 0, 36, 200);
  return { slider, onVolumeChange, receive: (next: number) => rerender(ui(next)) };
}

const flush = (ms = 0) => act(() => vi.advanceTimersByTimeAsync(ms));

describe('Fader', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it.each([
    ['ArrowUp', 0.51],
    ['ArrowDown', 0.49],
    ['PageUp', 0.6],
    ['PageDown', 0.4],
    ['Home', 0],
    ['End', 1],
  ])('%s leva a %d', async (key, expected) => {
    const { slider, onVolumeChange } = renderFader();
    fireEvent.keyDown(slider, { key });
    expect(onVolumeChange).toHaveBeenCalledWith(expected);
    expect(slider).toHaveAttribute('aria-valuenow', String(expected * 100));
    await flush();
  });

  it('acumula teclas seguidas antes de o estado novo chegar', async () => {
    const { slider, onVolumeChange } = renderFader();
    for (let i = 0; i < 5; i += 1) fireEvent.keyDown(slider, { key: 'ArrowUp' });
    await flush();
    expect(onVolumeChange).toHaveBeenLastCalledWith(0.55);
  });

  it('a roda move 2% por clique e o duplo clique volta a 70%', async () => {
    const { slider, onVolumeChange } = renderFader();
    fireEvent.wheel(slider, { deltaY: -100 });
    await flush();
    expect(onVolumeChange).toHaveBeenLastCalledWith(0.52);
    fireEvent.doubleClick(slider);
    await flush();
    expect(onVolumeChange).toHaveBeenLastCalledWith(0.7);
  });

  it('no arraste, segue o ponteiro e ignora o estado de fora', async () => {
    const { slider, onVolumeChange, receive } = renderFader();
    fireEvent.pointerDown(slider, { button: 0, clientY: 100 });
    fireEvent.pointerMove(slider, { clientY: 40 });
    receive(0.1);
    await flush(1000);
    expect(slider).toHaveAttribute('aria-valuenow', '80');

    fireEvent.pointerUp(slider);
    expect(onVolumeChange).toHaveBeenLastCalledWith(0.8);
    receive(0.8);
    await flush(1000);
    receive(0.3);
    expect(slider).toHaveAttribute('aria-valuenow', '30');
  });

  it('com um envio lento, pula os intermediários e manda o último', async () => {
    let finish = () => {};
    const slow = vi.fn((_volume: number) => new Promise<void>((resolve) => (finish = resolve)));
    const { slider } = renderFader(0.5, slow);
    fireEvent.pointerDown(slider, { button: 0, clientY: 80 });
    [60, 40, 20].forEach((clientY) => fireEvent.pointerMove(slider, { clientY }));
    fireEvent.pointerUp(slider);
    expect(slow.mock.calls).toEqual([[0.6]]);
    finish();
    await flush();
    expect(slow.mock.calls).toEqual([[0.6], [0.9]]);
    finish();
    await flush();
  });
});
