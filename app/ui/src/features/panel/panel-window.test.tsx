import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import type { DemoScenario } from '../../demo/demo-backend';
import { createRecordingBackend } from '../../test/recording-backend';
import { PanelWindow } from './panel-window';

async function openPanel(scenario?: DemoScenario) {
  const { backend, commands } = createRecordingBackend(scenario);
  const hidePanel = vi.spyOn(backend, 'hidePanel');
  const openMixer = vi.spyOn(backend, 'openMixer');
  render(<PanelWindow backend={backend} />);
  await screen.findByRole('region', { name: 'Chat' });
  return { backend, commands, hidePanel, openMixer, user: userEvent.setup() };
}

describe('painel da bandeja', () => {
  it('mostra o geral e só os canais com programa aberto', async () => {
    await openPanel();
    const regions = screen.getAllByRole('region').map((region) => region.getAttribute('aria-label'));
    expect(regions).toEqual(expect.arrayContaining(['Geral', 'Jogo', 'Chat', 'Mídia', 'Auxiliar']));
    expect(regions).not.toContain('Microfone');
    const media = within(screen.getByRole('region', { name: 'Mídia' }));
    expect(media.getAllByRole('slider').map((slider) => slider.getAttribute('aria-label'))).toEqual([
      'Mídia',
      'Spotify',
      'Zen Browser',
    ]);
  });

  it('esconde o programa fechado, mesmo com canal escolhido', async () => {
    const { backend } = await openPanel();
    await act(async () => {
      await backend.execute({ type: 'routeApplication', executable: 'vlc.exe', channel: 'chat' });
    });
    expect(screen.queryByRole('slider', { name: 'Vlc' })).toBeNull();
  });

  it('muda e silencia só o programa', async () => {
    const { backend, commands, user } = await openPanel();
    const before = (await backend.getState()).channels;
    fireEvent.keyDown(screen.getByRole('slider', { name: 'Discord' }), { key: 'PageDown' });
    await user.click(screen.getByRole('button', { name: 'Silenciar Discord' }));
    expect(commands).toEqual([
      { type: 'setApplicationVolume', executable: 'discord.exe', volume: 0.9 },
      { type: 'setApplicationMuted', executable: 'discord.exe', muted: true },
    ]);
    const { applicationLevels, channels } = await backend.getState();
    expect(applicationLevels).toMatchObject({ 'discord.exe': { volume: 0.9, muted: true } });
    expect(channels).toEqual(before);
  });

  it('o arraste anda na horizontal e o duplo clique volta a 100%', async () => {
    const { commands } = await openPanel();
    const slider = screen.getByRole('slider', { name: 'Discord' });
    slider.getBoundingClientRect = () => new DOMRect(100, 0, 200, 20);
    fireEvent.pointerDown(slider, { button: 0, clientX: 150 });
    fireEvent.pointerUp(slider);
    await waitFor(() => expect(commands).toHaveLength(1));
    expect(commands[0]).toMatchObject({ type: 'setApplicationVolume', volume: 0.25 });
    fireEvent.doubleClick(slider);
    await waitFor(() => expect(commands[1]).toMatchObject({ volume: 1 }));
  });

  it('o canal e o geral mudam só o que você ouve', async () => {
    const { commands, user } = await openPanel();
    fireEvent.keyDown(screen.getByRole('slider', { name: 'Chat' }), { key: 'End' });
    await user.click(screen.getByRole('button', { name: 'Silenciar Geral' }));
    expect(commands).toEqual([
      { type: 'setVolume', target: 'chat', mix: 'monitor', volume: 1 },
      { type: 'setMuted', target: 'master', mix: 'monitor', muted: true },
    ]);
  });

  it('o canal bloqueado não muda, mas o programa dele sim', async () => {
    const { commands, user } = await openPanel();
    const chat = screen.getByRole('slider', { name: 'Chat' });
    fireEvent.contextMenu(chat);
    await user.click(screen.getByRole('menuitem', { name: 'Bloquear volume' }));
    await waitFor(() => expect(chat).toHaveAttribute('aria-readonly', 'true'));
    fireEvent.keyDown(chat, { key: 'Home' });
    fireEvent.keyDown(screen.getByRole('slider', { name: 'Discord' }), { key: 'Home' });
    expect(commands).toEqual([
      { type: 'setVolumeLocked', target: 'chat', mix: 'monitor', locked: true },
      { type: 'setApplicationVolume', executable: 'discord.exe', volume: 0 },
    ]);
  });

  it('o programa não tem menu, e Esc fecha o menu sem fechar o painel', async () => {
    const { hidePanel, user } = await openPanel();
    fireEvent.contextMenu(screen.getByRole('slider', { name: 'Discord' }));
    expect(screen.queryByRole('menu')).toBeNull();
    fireEvent.contextMenu(screen.getByRole('slider', { name: 'Geral' }));
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('menu')).toBeNull();
    expect(hidePanel).not.toHaveBeenCalled();
  });

  it('Esc fecha o painel e o botão abre o mixer', async () => {
    const { hidePanel, openMixer, user } = await openPanel();
    await user.keyboard('{Escape}');
    expect(hidePanel).toHaveBeenCalledOnce();
    await user.click(screen.getByRole('button', { name: 'Abrir o Telstar' }));
    expect(openMixer).toHaveBeenCalledOnce();
  });

  it('avisa quando a saída falhou', async () => {
    await openPanel('failure');
    expect(await screen.findByText('O dispositivo foi desconectado.')).toBeVisible();
  });
});
