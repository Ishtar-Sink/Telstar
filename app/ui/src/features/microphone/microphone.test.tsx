import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import type { MicrophoneTestAction } from '../../shared/contract';
import { createRecordingBackend } from '../../test/recording-backend';
import { MixerWindow } from '../mixer/mixer-window';

async function openMicrophone(fail?: string) {
  const { backend, commands } = createRecordingBackend();
  const actions: MicrophoneTestAction[] = [];
  const spied = {
    ...backend,
    async controlMicrophoneTest(action: MicrophoneTestAction) {
      actions.push(action);
      if (fail && action.type !== 'stop') throw fail;
      return backend.controlMicrophoneTest(action);
    },
  };
  render(<MixerWindow backend={spied} />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Ajustar e testar' }));
  return { actions, commands, user };
}

describe('redução de ruído', () => {
  it('muda o tipo e a força sem mexer no resto', async () => {
    const { commands, user } = await openMicrophone();
    await user.click(screen.getByRole('radio', { name: 'Avançada' }));
    fireEvent.change(screen.getByRole('slider', { name: 'Intensidade' }), { target: { value: '0.5' } });
    await waitFor(() => expect(commands).toHaveLength(2));
    expect(commands[1]).toEqual({
      type: 'setMicrophoneProcessing',
      settings: {
        noiseSuppression: true,
        suppressionModel: 'advanced',
        suppressionStrength: 0.5,
        gateEnabled: false,
        gateThresholdDb: -45,
      },
    });
  });

  it('com o tipo NVIDIA e sem o componente, diz de onde instalar', async () => {
    const { commands, user } = await openMicrophone();
    expect(screen.queryByText('Componente da NVIDIA não instalado')).not.toBeInTheDocument();
    await user.click(screen.getByRole('radio', { name: 'NVIDIA' }));
    expect(await screen.findByText('Componente da NVIDIA não instalado')).toBeVisible();
    expect(screen.getByRole('button', { name: 'Copiar endereço' })).toBeVisible();
    await waitFor(() =>
      expect(commands.at(-1)).toMatchObject({ settings: { suppressionModel: 'nvidia' } }),
    );
  });

  it('grava, compara as versões e para ao fechar', async () => {
    const { actions, user } = await openMicrophone();
    await user.click(screen.getByRole('button', { name: 'Gravar' }));
    await user.click(await screen.findByRole('button', { name: 'Parar e ouvir' }));
    await user.click(await screen.findByRole('radio', { name: 'Original' }));
    await waitFor(() => expect(screen.getByRole('radio', { name: 'Original' })).toBeChecked());
    await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
    expect(actions).toEqual([
      { type: 'record' },
      { type: 'play', treated: true },
      { type: 'play', treated: false },
      { type: 'stop' },
    ]);
  });

  it('explica por que não deu para gravar', async () => {
    const { user } = await openMicrophone('O microfone selecionado não está ativo.');
    await user.click(screen.getByRole('button', { name: 'Gravar' }));
    expect(await screen.findByText('O microfone selecionado não está ativo.')).toBeVisible();
  });
});
