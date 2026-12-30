import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { createDemoBackend } from '../../demo/demo-backend';
import { MixerWindow } from '../mixer/mixer-window';

vi.mock('../../shared/platform', () => ({ IS_LINUX: true }));

it('no Linux, mostra os dispositivos do app e não pede cabos nem surround', async () => {
  const user = userEvent.setup();
  render(<MixerWindow backend={createDemoBackend({ latencyMs: 0 })} />);
  await user.click(await screen.findByRole('button', { name: 'Configurações' }));
  await user.click(screen.getByRole('tab', { name: 'Dispositivos' }));

  const own = within(screen.getByRole('region', { name: 'Dispositivos virtuais' }));
  expect(own.getByText('Telstar Live')).toBeVisible();
  expect(own.getByText('Telstar Microfone')).toBeVisible();
  expect(own.getAllByText('Ativo')).toHaveLength(3);
  expect(screen.queryByText(/[Cc]abo/)).not.toBeInTheDocument();
  expect(screen.queryByRole('switch', { name: 'Ouço por fone' })).not.toBeInTheDocument();
});
