import { invoke } from '@tauri-apps/api/core';

import { tauriBackend } from './backend';
import type { Command } from './contract';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => null), isTauri: () => true }));

it('usa os nomes e os argumentos dos comandos do Rust', async () => {
  const command: Command = { type: 'setVolume', target: 'chat', mix: 'monitor', volume: 0.5 };
  await tauriBackend.getState();
  await tauriBackend.getDevices();
  await tauriBackend.getApplications();
  await tauriBackend.getStatus();
  await tauriBackend.getMeters();
  await tauriBackend.execute(command);
  await tauriBackend.hideVolumeOverlay();
  expect(vi.mocked(invoke).mock.calls).toEqual([
    ['get_state'],
    ['get_devices'],
    ['get_applications'],
    ['get_status'],
    ['get_meters'],
    ['execute', { command }],
    ['hide_volume_overlay'],
  ]);
});
