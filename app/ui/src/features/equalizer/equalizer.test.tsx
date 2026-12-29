import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { BAND_FREQUENCIES } from '../../shared/contract';
import { createRecordingBackend } from '../../test/recording-backend';
import { MixerWindow } from '../mixer/mixer-window';

async function openEqualizer() {
  const { backend, commands } = createRecordingBackend();
  render(<MixerWindow backend={backend} />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Equalizador de Jogo: Plano' }));
  return { commands, user };
}

it('filtra por categoria, aplica e mostra o escolhido na faixa do canal', async () => {
  const { commands, user } = await openEqualizer();
  await user.click(screen.getByRole('button', { name: 'Filmes e vídeos' }));
  expect(screen.queryByRole('button', { name: /^Passos/ })).toBeNull();
  expect(screen.getByRole('button', { name: /^Séries/ })).toBeVisible();
  await user.click(screen.getByRole('button', { name: 'Jogos' }));
  await user.click(screen.getByRole('button', { name: /^Passos/ }));
  expect(commands).toEqual([{ type: 'applyEqualizerPreset', channel: 'game', preset: 'footsteps' }]);
  await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
  expect(await screen.findByRole('button', { name: 'Equalizador de Jogo: Passos' })).toBeVisible();
});

it('mexe numa faixa só, salva o ajuste e o exclui', async () => {
  const { commands, user } = await openEqualizer();
  fireEvent.change(screen.getByRole('slider', { name: '1 quilohertz' }), {
    target: { value: '4.5' },
  });
  const bands = BAND_FREQUENCIES.map((frequency) => (frequency === 1000 ? 4.5 : 0));
  await waitFor(() =>
    expect(commands).toEqual([{ type: 'setEqualizerBands', channel: 'game', bands }]),
  );

  await user.type(screen.getByRole('textbox', { name: 'Salvar como' }), 'Meu som');
  await user.click(screen.getByRole('button', { name: 'Salvar ajuste' }));
  await user.click(await screen.findByRole('button', { name: 'Excluir Meu som' }));
  expect(commands.slice(1)).toEqual([
    { type: 'saveEqualizerPreset', channel: 'game', name: 'Meu som' },
    { type: 'removeEqualizerPreset', preset: 'preset-1' },
  ]);
  await waitFor(() => expect(screen.queryByRole('button', { name: 'Excluir Meu som' })).toBeNull());
});

it('desenha a curva arrastando e ignora o ponteiro sem o botão', async () => {
  const { commands } = await openEqualizer();
  const plot = screen.getByRole('group', { name: 'Faixas' });
  const width = BAND_FREQUENCIES.length * 10;
  plot.getBoundingClientRect = () => new DOMRect(0, 0, width, 240);
  fireEvent.pointerMove(plot, { clientX: 5, clientY: 0 });
  fireEvent.pointerDown(plot, { clientX: 5, clientY: 60, buttons: 1 });
  fireEvent.pointerMove(plot, { clientX: 15, clientY: 180, buttons: 1 });
  await waitFor(() =>
    expect(commands.at(-1)).toMatchObject({
      type: 'setEqualizerBands',
      bands: BAND_FREQUENCIES.map((_, index) => [6, -6][index] ?? 0),
    }),
  );
});

it('troca de canal sem sair da tela', async () => {
  const { commands, user } = await openEqualizer();
  await user.click(screen.getByRole('button', { name: 'Chat' }));
  await user.click(screen.getByRole('button', { name: /^Rock/ }));
  expect(commands).toEqual([{ type: 'applyEqualizerPreset', channel: 'chat', preset: 'rock' }]);
});
