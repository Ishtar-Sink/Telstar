import { createEvent, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import type { DemoScenario } from '../../demo/demo-backend';
import { createRecordingBackend } from '../../test/recording-backend';
import { MixerWindow } from './mixer-window';

async function openMixer(scenario?: DemoScenario) {
  const { backend, commands } = createRecordingBackend(scenario);
  render(<MixerWindow backend={backend} />);
  await screen.findByRole('region', { name: 'Geral' });
  return { backend, commands, user: userEvent.setup() };
}

const volumes = () =>
  Object.fromEntries(
    screen
      .getAllByRole('slider')
      .map((slider) => [slider.getAttribute('aria-label'), slider.getAttribute('aria-valuenow')]),
  );

async function openSettings(user: ReturnType<typeof userEvent.setup>, section: string) {
  await user.click(screen.getByRole('button', { name: 'Configurações' }));
  await user.click(screen.getByRole('tab', { name: section }));
}

describe('controles independentes', () => {
  it.each(['Geral para você', 'Chat para você', 'Chat na live'])(
    'mover "%s" não move nenhum outro',
    async (name) => {
      const { backend } = await openMixer();
      const before = volumes();
      fireEvent.keyDown(screen.getByRole('slider', { name }), { key: 'Home' });
      await waitFor(async () => {
        const { master, channels } = await backend.getState();
        const all = [master, ...channels.map((channel) => channel.levels)];
        expect(all.flatMap((mix) => [mix.monitor, mix.stream]).filter((l) => l.volume === 0)).toHaveLength(1);
      });
      expect(volumes()).toEqual({ ...before, [name]: '0' });
    },
  );

  it('silencia só a mixagem escolhida, com o valor explícito', async () => {
    const { commands, user } = await openMixer();
    await user.click(screen.getByRole('button', { name: 'Silenciar Chat na live' }));
    expect(commands).toEqual([{ type: 'setMuted', target: 'chat', mix: 'stream', muted: true }]);
    expect(screen.getByRole('button', { name: 'Silenciar Chat na live' })).toBePressed();
    expect(screen.getByRole('button', { name: 'Silenciar Chat para você' })).not.toBePressed();
  });

  it('avisa nos canais quando o geral corta a mixagem', async () => {
    const { user } = await openMixer();
    const warning = /^Sem saída/;
    expect(screen.queryByTitle(warning)).toBeNull();
    await user.click(screen.getByRole('button', { name: 'Silenciar Geral na live' }));
    const chat = within(screen.getByRole('region', { name: 'Chat' }));
    expect(await chat.findAllByTitle(warning)).toHaveLength(1);
    expect(within(screen.getByRole('region', { name: 'Geral' })).queryByTitle(warning)).toBeNull();
    expect(chat.getByRole('button', { name: 'Silenciar Chat na live' })).not.toBePressed();
  });
});

describe('volume bloqueado', () => {
  const rightClick = (name: string) => fireEvent.contextMenu(screen.getByRole('slider', { name }));

  it('o botão direito bloqueia só aquela mixagem', async () => {
    const { commands, user } = await openMixer();
    rightClick('Chat na live');
    await user.click(screen.getByRole('menuitem', { name: 'Bloquear volume' }));
    const live = screen.getByRole('slider', { name: 'Chat na live' });
    await waitFor(() => expect(live).toHaveAttribute('aria-readonly', 'true'));
    expect(live).toHaveFocus();
    fireEvent.keyDown(live, { key: 'Home' });
    fireEvent.doubleClick(live);
    fireEvent.wheel(live, { deltaY: 300 });
    fireEvent.keyDown(screen.getByRole('slider', { name: 'Chat para você' }), { key: 'End' });
    await user.click(screen.getByRole('button', { name: 'Silenciar Chat na live' }));
    rightClick('Chat na live');
    await user.click(screen.getByRole('menuitem', { name: 'Desbloquear volume' }));
    const lock = { type: 'setVolumeLocked', target: 'chat', mix: 'stream' };
    expect(commands).toEqual([
      { ...lock, locked: true },
      { type: 'setVolume', target: 'chat', mix: 'monitor', volume: 1 },
      { type: 'setMuted', target: 'chat', mix: 'stream', muted: true },
      { ...lock, locked: false },
    ]);
  });

  it('o menu fecha com Esc e com um clique fora', async () => {
    const { commands, user } = await openMixer();
    rightClick('Geral para você');
    expect(screen.getByRole('menuitem', { name: 'Bloquear volume' })).toHaveFocus();
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('menu')).toBeNull();
    rightClick('Geral para você');
    fireEvent.pointerDown(document.body);
    expect(screen.queryByRole('menu')).toBeNull();
    expect(commands).toEqual([]);
  });

  it('o menu do canal bloqueia e libera as duas mixagens', async () => {
    const { commands, user } = await openMixer();
    const menu = screen.getByRole('button', { name: 'Opções de Microfone' });
    await user.click(menu);
    await user.click(screen.getByRole('menuitem', { name: 'Bloquear os dois volumes' }));
    await user.click(menu);
    await user.click(await screen.findByRole('menuitem', { name: 'Desbloquear os dois volumes' }));
    const lock = { type: 'setVolumeLocked', target: 'mic', mix: 'both' };
    expect(commands).toEqual([
      { ...lock, locked: true },
      { ...lock, locked: false },
    ]);
  });
});

describe('modo streamer', () => {
  it('desligado, cada canal fica com um volume, e a Live volta como estava', async () => {
    const { backend, commands, user } = await openMixer();
    const before = volumes();
    await user.click(screen.getByRole('switch', { name: 'Modo streamer' }));
    const microphone = await screen.findByRole('slider', { name: 'Microfone' });
    expect(Object.keys(volumes())).toEqual(
      ['Geral', 'Jogo', 'Chat', 'Mídia', 'Auxiliar', 'Microfone'],
    );
    expect(microphone).toHaveAttribute('aria-valuenow', before['Microfone na live']);
    await user.click(screen.getByRole('button', { name: 'Silenciar Microfone' }));
    await user.click(screen.getByRole('button', { name: 'Opções de Chat' }));
    await user.click(screen.getByRole('menuitem', { name: 'Bloquear volume' }));
    await waitFor(async () => {
      const chat = (await backend.getState()).channels.find(({ id }) => id === 'chat')!;
      expect([chat.levels.monitor.locked, chat.levels.stream.locked]).toEqual([true, false]);
    });

    await user.click(screen.getByRole('switch', { name: 'Modo streamer' }));
    await screen.findByRole('slider', { name: 'Chat na live' });
    expect(volumes()).toEqual(before);
    expect(commands).toEqual([
      { type: 'setStreamerMode', enabled: false },
      { type: 'setMuted', target: 'mic', mix: 'stream', muted: true },
      { type: 'setVolumeLocked', target: 'chat', mix: 'both', locked: true },
      { type: 'setStreamerMode', enabled: true },
    ]);
  });

  it('desligado, o cabo da live sai das configurações e fica livre', async () => {
    const { user } = await openMixer('simple');
    await openSettings(user, 'Dispositivos');
    await user.click(screen.getByText('Configuração dos cabos'));
    expect(screen.queryByRole('button', { name: /Som da live/ })).toBeNull();
    await user.click(screen.getByRole('button', { name: /Microfone tratado/ }));
    await user.click(screen.getByRole('option', { name: /CABLE-A Input/ }));
    expect(await screen.findByText(/selecione “CABLE-A Output”/)).toBeVisible();
    expect(screen.queryByText(/já usa este dispositivo/)).toBeNull();
  });

  it('desligado, a primeira abertura pede só o cabo gratuito', async () => {
    const { user } = await openMixer('first-run');
    expect(await screen.findByText(/desligue o Modo streamer/)).toBeVisible();
    await user.click(screen.getByRole('switch', { name: 'Modo streamer' }));
    expect(await screen.findByText(/Instale VB-CABLE, de/)).toBeVisible();
  });
});

describe('programas', () => {
  it('renomeia e volta ao nome original', async () => {
    const { commands, user } = await openMixer();
    const rename = async (current: RegExp, name: string) => {
      await user.click(await screen.findByRole('button', { name: current }));
      await user.click(screen.getByRole('menuitem', { name: 'Renomear…' }));
      const field = screen.getByRole('textbox', { name: 'Nome' });
      await user.clear(field);
      if (name) await user.type(field, name);
      await user.click(screen.getByRole('button', { name: 'Salvar' }));
    };
    await rename(/^Spotify/, 'Minhas músicas');
    await rename(/^Minhas músicas/, '');
    expect(await screen.findByRole('button', { name: /^Spotify/ })).toBeVisible();
    expect(commands).toEqual([
      { type: 'renameApplication', executable: 'spotify.exe', name: 'Minhas músicas' },
      { type: 'renameApplication', executable: 'spotify.exe', name: null },
    ]);
  });

  it('mostra no canal padrão os que não têm rota', async () => {
    await openMixer();
    const list = screen.getByRole('region', { name: 'Programas em Auxiliar' });
    expect(await within(list).findByRole('button', { name: /Steam, sem som agora/ })).toBeVisible();
  });

  it('move pelo menu e volta ao canal padrão', async () => {
    const { commands, user } = await openMixer();
    await user.click(await screen.findByRole('button', { name: /^Spotify/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Mover para Chat' }));
    const chat = screen.getByRole('region', { name: 'Programas em Chat' });
    await user.click(await within(chat).findByRole('button', { name: /^Spotify/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Voltar ao canal padrão' }));
    expect(commands).toEqual([
      { type: 'routeApplication', executable: 'spotify.exe', channel: 'chat' },
      { type: 'routeApplication', executable: 'spotify.exe', channel: null },
    ]);
  });

  it('move ao soltar em outro canal e ignora o próprio', async () => {
    const { commands } = await openMixer();
    const chip = (await screen.findByRole('button', { name: /^Spotify/ })).parentElement!;
    const data = new Map<string, string>();
    const dataTransfer = {
      setData: (type: string, value: string) => data.set(type, value),
      getData: (type: string) => data.get(type) ?? '',
      get types() {
        return [...data.keys()];
      },
    };
    const send = (type: 'dragStart' | 'drop', target: Element) =>
      fireEvent(target, createEvent[type](target, { dataTransfer }));

    send('dragStart', chip);
    send('drop', screen.getByRole('region', { name: 'Mídia' }));
    expect(commands).toEqual([]);
    send('drop', screen.getByRole('region', { name: 'Jogo' }));
    expect(commands).toEqual([
      { type: 'routeApplication', executable: 'spotify.exe', channel: 'game' },
    ]);
  });
});

describe('canais', () => {
  async function choose(user: ReturnType<typeof userEvent.setup>, channel: string, item: string) {
    await user.click(screen.getByRole('button', { name: `Opções de ${channel}` }));
    await user.click(screen.getByRole('menuitem', { name: item }));
  }

  it('renomeia, move, define o padrão, remove e adiciona', async () => {
    const { commands, user } = await openMixer();
    await choose(user, 'Chat', 'Nome e cor…');
    await user.clear(screen.getByRole('textbox', { name: 'Nome' }));
    await user.type(screen.getByRole('textbox', { name: 'Nome' }), 'Amigos');
    await user.click(screen.getByRole('button', { name: 'Salvar' }));
    await screen.findByRole('region', { name: 'Amigos' });

    await choose(user, 'Amigos', 'Mover para a direita');
    await choose(user, 'Amigos', 'Definir como canal padrão');
    await choose(user, 'Jogo', 'Remover canal…');
    await user.click(screen.getByRole('button', { name: 'Remover' }));
    await user.click(screen.getByRole('button', { name: 'Adicionar canal' }));
    await user.type(screen.getByRole('textbox', { name: 'Nome' }), 'Alertas');
    await user.click(screen.getByRole('button', { name: 'Adicionar' }));

    expect(commands).toEqual([
      { type: 'updateChannel', id: 'chat', name: 'Amigos', color: '#38bdf8' },
      { type: 'moveChannel', id: 'chat', index: 2 },
      { type: 'setDefaultChannel', id: 'chat' },
      { type: 'removeChannel', id: 'game' },
      { type: 'addChannel', name: 'Alertas', color: '#ef4444' },
    ]);
    expect(await screen.findByRole('region', { name: 'Alertas' })).toBeVisible();
  });

  it('não oferece remover o canal padrão', async () => {
    const { user } = await openMixer();
    await user.click(screen.getByRole('button', { name: 'Opções de Auxiliar' }));
    expect(screen.queryByRole('menuitem', { name: 'Remover canal…' })).not.toBeInTheDocument();
  });
});

describe('configurações', () => {
  it('ocupam a janela e voltam ao mixer', async () => {
    const { user } = await openMixer();
    await openSettings(user, 'Sistema');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(screen.queryByRole('region', { name: 'Geral' })).toBeNull();
    await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
    expect(screen.getByRole('region', { name: 'Geral' })).toBeVisible();
  });

  it('escolhe e limpa um dispositivo', async () => {
    const { commands, user } = await openMixer();
    await openSettings(user, 'Dispositivos');
    const monitor = screen.getByRole('button', { name: /Caixas ou fone/ });
    await user.click(monitor);
    await user.click(screen.getByRole('option', { name: /Alto-falantes/ }));
    await user.click(monitor);
    await user.click(screen.getByRole('option', { name: 'Nenhum' }));
    expect(commands).toEqual([
      { type: 'setDevice', role: 'monitor', device: 'speakers' },
      { type: 'setDevice', role: 'monitor', device: null },
    ]);
  });

  it('a entrada de chamadas diz o que selecionar no programa e aparece no mixer', async () => {
    const { commands, user } = await openMixer();
    await openSettings(user, 'Dispositivos');
    await user.click(screen.getByText('Configuração dos cabos'));
    const treated = screen.getByRole('button', { name: /Microfone tratado/ });
    await user.click(treated);
    await user.click(screen.getByRole('option', { name: 'Nenhum' }));
    await user.click(screen.getByRole('button', { name: /Entrada de chamadas/ }));
    await user.click(screen.getByRole('option', { name: /CABLE-B Input/ }));
    expect(commands).toEqual([
      { type: 'setDevice', role: 'virtualMicrophone', device: null },
      { type: 'setDevice', role: 'calls', device: 'cable-b-in' },
    ]);
    expect(await screen.findByText(/selecione “CABLE-B Input .*” como alto-falante/)).toBeVisible();
    await user.click(screen.getByRole('button', { name: 'Voltar ao mixer' }));
    expect(await screen.findByText('Chamadas')).toBeVisible();
  });

  it('manda cada grupo inteiro, sem uma mudança desfazer a outra', async () => {
    const { commands, user } = await openMixer();
    await openSettings(user, 'Microfone');
    fireEvent.click(screen.getByRole('switch', { name: 'Reduzir ruído' }));
    fireEvent.click(screen.getByRole('switch', { name: 'Silenciar entre falas' }));
    fireEvent.change(await screen.findByRole('slider', { name: 'Limiar de abertura' }), {
      target: { value: '-30' },
    });
    await waitFor(() =>
      expect(commands.at(-1)).toEqual({
        type: 'setMicrophoneProcessing',
        settings: {
          noiseSuppression: false,
          suppressionModel: 'light',
          suppressionStrength: 1,
          gateEnabled: true,
          gateThresholdDb: -30,
        },
      }),
    );
  });

  it('troca a cor de cada canal por uma cor só na barra de volume', async () => {
    const { commands, user } = await openMixer();
    await openSettings(user, 'Avisos na tela');
    const perChannel = screen.getByRole('switch', { name: 'Usar a cor de cada canal' });
    await user.click(perChannel);
    expect(await screen.findByText('Cor do volume')).toBeVisible();
    await user.click(perChannel);
    expect(commands).toEqual([
      { type: 'setOverlay', settings: expect.objectContaining({ volumeColor: '#e74856' }) },
      { type: 'setOverlay', settings: expect.objectContaining({ volumeColor: null }) },
    ]);
  });

  it('manda a sobreposição e o comportamento', async () => {
    const { commands, user } = await openMixer();
    await openSettings(user, 'Avisos na tela');
    await user.click(screen.getByRole('switch', { name: 'Tocar um som ao silenciar' }));
    await user.click(screen.getByRole('tab', { name: 'Sistema' }));
    await user.click(screen.getByRole('switch', { name: 'Usar o Telstar como saída padrão' }));
    expect(commands).toEqual([
      { type: 'setOverlay', settings: expect.objectContaining({ cueEnabled: false, cueVolume: 0.6 }) },
      {
        type: 'setBehavior',
        settings: { manageDefaultDevice: true, startWithWindows: false, fallbackVolumeLimit: 0.4 },
      },
    ]);
  });
});

describe('avisos', () => {
  it('na primeira abertura, diz quais cabos faltam e abre Dispositivos', async () => {
    const { user } = await openMixer('first-run');
    expect(await screen.findByText(/Instale VB-CABLE e VB-CABLE A\+B/)).toBeVisible();
    await user.click(screen.getByRole('button', { name: 'Abrir Dispositivos' }));
    expect(screen.getByRole('tab', { name: 'Dispositivos' })).toHaveAttribute('aria-selected', 'true');
  });

  it('com os cabos instalados, preenche os papéis deles', async () => {
    const { commands, user } = await openMixer('unconfigured');
    await user.click(await screen.findByRole('button', { name: 'Abrir Dispositivos' }));
    await user.click(screen.getByRole('button', { name: 'Selecionar cabos automaticamente' }));
    await waitFor(() =>
      expect(commands).toEqual([
        { type: 'setDevice', role: 'sink', device: 'cable-in' },
        { type: 'setDevice', role: 'stream', device: 'cable-a-in' },
        { type: 'setDevice', role: 'virtualMicrophone', device: 'cable-b-in' },
      ]),
    );
  });

  it('avisa quando um dispositivo falha', async () => {
    await openMixer('failure');
    expect(await screen.findByText('Falha em um dispositivo')).toBeVisible();
    expect(screen.queryByText('Áudio ativo')).not.toBeInTheDocument();
  });

  it('mostra o erro de um comando recusado', async () => {
    const { backend } = createRecordingBackend();
    backend.execute = () => Promise.reject('canal desconhecido: chat');
    render(<MixerWindow backend={backend} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Silenciar Chat na live' }));
    expect(await screen.findByText(/canal desconhecido: chat/)).toBeVisible();
  });
});

it('a etiqueta mostra o volume do programa que não está em 100%', async () => {
  await openMixer('many');
  expect(await screen.findByRole('button', { name: /^Spotify, 50%/ })).toBeVisible();
  expect(screen.getByRole('button', { name: /^Discord, Mudo/ })).toBeVisible();
  expect(screen.getByRole('button', { name: /^Path of Exile 2: opções/ })).toBeVisible();
});
