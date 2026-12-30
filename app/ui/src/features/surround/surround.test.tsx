import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { createDemoState, DEMO_DEVICES } from '../../demo/demo-data';
import type { DemoScenario } from '../../demo/demo-backend';
import { createRecordingBackend } from '../../test/recording-backend';
import { MixerWindow } from '../mixer/mixer-window';
import { findSurroundBlocker } from './surround-output';

async function openMixer(scenario?: DemoScenario) {
  const { backend, commands } = createRecordingBackend(scenario);
  render(<MixerWindow backend={backend} />);
  const user = userEvent.setup();
  await screen.findByRole('button', { name: 'Equalizador de Jogo: Plano' });
  return { commands, user };
}

it('liga o surround do canal, mostra no mixer e não o oferece ao microfone', async () => {
  const { commands, user } = await openMixer();
  await user.click(screen.getByRole('button', { name: 'Equalizador de Jogo: Plano' }));
  await user.click(screen.getByRole('switch', { name: 'Surround em fones' }));
  expect(commands).toEqual([{ type: 'setSurround', channel: 'game', enabled: true }]);
  expect(screen.queryByText(/está em estéreo/)).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Microfone' }));
  expect(screen.queryByRole('switch', { name: 'Surround em fones' })).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
  expect(
    screen.getByRole('button', { name: 'Equalizador de Jogo: Plano, com surround' }),
  ).toBeVisible();
});

it('explica como configurar o cabo que está em estéreo', async () => {
  const { user } = await openMixer('stereo-cable');
  await user.click(screen.getByRole('button', { name: 'Equalizador de Jogo: Plano' }));
  await user.click(screen.getByRole('switch', { name: 'Surround em fones' }));
  expect(await screen.findByText('CABLE Input está em estéreo')).toBeVisible();
});

it('deixa corrigir se a saída é fone', async () => {
  const { commands, user } = await openMixer();
  await user.click(screen.getByRole('button', { name: 'Configurações' }));
  const headphones = await screen.findByRole('switch', { name: 'Ouço por fone' });
  expect(headphones).toBeChecked();
  await user.click(headphones);
  expect(commands).toEqual([{ type: 'setHeadphones', device: 'headset', enabled: false }]);
  expect(headphones).not.toBeChecked();
});

it('aponta o que impede o surround, primeiro o cabo', () => {
  const state = createDemoState();
  const stereo = DEMO_DEVICES.map((device) => ({ ...device, channels: 2 }));
  expect(findSurroundBlocker(state, DEMO_DEVICES)).toBeNull();
  expect(findSurroundBlocker(state, stereo)?.reason).toBe('cable');
  state.devices.monitor = 'speakers';
  expect(findSurroundBlocker(state, DEMO_DEVICES)?.reason).toBe('speakers');
  state.headphones.speakers = true;
  expect(findSurroundBlocker(state, DEMO_DEVICES)).toBeNull();
  const unknown = DEMO_DEVICES.map((device) => ({ ...device, channels: 0 }));
  expect(findSurroundBlocker(state, unknown)).toBeNull();
});
