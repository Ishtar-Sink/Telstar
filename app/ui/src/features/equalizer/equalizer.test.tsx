import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { createRecordingBackend } from '../../test/recording-backend';
import { MixerWindow } from '../mixer/mixer-window';

async function openEqualizer() {
  const { backend, commands } = createRecordingBackend();
  render(<MixerWindow backend={backend} />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Equalizador de Jogo: Plano' }));
  return { commands, user };
}

it('troca de ajuste e mostra o escolhido na faixa do canal', async () => {
  const { commands, user } = await openEqualizer();
  await user.click(screen.getByRole('button', { name: /^Ajuste/ }));
  await user.click(screen.getByRole('option', { name: 'Jogo: Passos' }));
  expect(commands).toEqual([{ type: 'applyEqualizerPreset', channel: 'game', preset: 'footsteps' }]);
  await user.click(screen.getByRole('button', { name: 'Fechar' }));
  expect(await screen.findByRole('button', { name: 'Equalizador de Jogo: Passos' })).toBeVisible();
});

it('mexe numa faixa só, salva o ajuste e o exclui', async () => {
  const { commands, user } = await openEqualizer();
  fireEvent.change(screen.getByRole('slider', { name: '1 quilohertz' }), { target: { value: '4.5' } });
  const bands = [0, 0, 0, 0, 0, 4.5, 0, 0, 0, 0];
  await waitFor(() =>
    expect(commands).toEqual([{ type: 'setEqualizerBands', channel: 'game', bands }]),
  );

  await user.type(screen.getByRole('textbox', { name: 'Salvar como' }), 'Meu som');
  await user.click(screen.getByRole('button', { name: 'Salvar ajuste' }));
  await user.click(await screen.findByRole('button', { name: 'Excluir ajuste' }));
  expect(commands.slice(1)).toEqual([
    { type: 'saveEqualizerPreset', channel: 'game', name: 'Meu som' },
    { type: 'removeEqualizerPreset', preset: 'preset-1' },
  ]);
  await waitFor(() => expect(screen.queryByRole('button', { name: 'Excluir ajuste' })).toBeNull());
});
