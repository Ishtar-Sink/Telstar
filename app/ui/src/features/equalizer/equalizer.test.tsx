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
  const filterBy = async (category: string) => {
    await user.click(screen.getByRole('button', { name: /^Categoria/ }));
    await user.click(screen.getByRole('option', { name: category }));
  };
  await filterBy('Filmes e vídeos');
  expect(screen.queryByRole('button', { name: /^Passos/ })).toBeNull();
  expect(screen.getByRole('button', { name: /^Séries/ })).toBeVisible();
  await filterBy('Jogos');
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

  await user.click(screen.getByRole('button', { name: 'Salvar…' }));
  await user.type(screen.getByRole('textbox', { name: 'Nome' }), 'Meu som');
  await user.click(screen.getByRole('button', { name: 'Salvar' }));
  const remove = await screen.findByRole('button', { name: 'Excluir Meu som' });

  await user.click(screen.getByRole('button', { name: 'Salvar…' }));
  expect(screen.getByRole('textbox', { name: 'Nome' })).toHaveValue('Meu som');
  expect(screen.getByRole('button', { name: 'Substituir' })).toBeEnabled();
  await user.click(screen.getByRole('button', { name: 'Cancelar' }));

  await user.click(remove);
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

it('nivela o volume com ajuste fino e mostra que está ligado', async () => {
  const { commands, user } = await openEqualizer();
  const slider = screen.getByRole('slider', { name: 'Nivelar volume' });
  expect(slider).toHaveAttribute('aria-valuetext', 'Desligado');
  fireEvent.change(slider, { target: { value: '0.37' } });
  await waitFor(() =>
    expect(commands).toEqual([{ type: 'setLeveling', channel: 'game', strength: 0.37 }]),
  );
  await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
  expect(
    screen.getByRole('button', { name: /^Equalizador de Jogo.*com volume nivelado$/ }),
  ).toBeVisible();
});
