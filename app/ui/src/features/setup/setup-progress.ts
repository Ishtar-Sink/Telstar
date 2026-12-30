import type { AudioDevice, DeviceRole, EngineStatus, MixerState } from '../../shared/contract';
import { DEVICE_ROLE_INFO, findCable, readDeviceRoles } from '../settings/device-roles';

export interface SetupProgress {
  /** Pacotes de cabos que não estão instalados e ainda fazem falta. */
  missingCables: string[];
  /** Nomes dos papéis indispensáveis sem dispositivo. */
  missingRoles: string[];
  isComplete: boolean;
}

/** Vendido na loja da VB-Audio; o VB-CABLE simples é gratuito. */
export const PAID_CABLES = 'VB-CABLE A+B';

/** Sem estes, não há mixagem para você nem, no modo streamer, para a live. */
const ESSENTIAL_ROLES: readonly DeviceRole[] = ['sink', 'monitor', 'stream'];

export function readSetup(devices: AudioDevice[], state: MixerState): SetupProgress {
  const { roles, chosen } = readDeviceRoles(state);
  const needsCable = (role: DeviceRole) => !chosen[role] && !findCable(devices, role);
  const missingCables: string[] = [];
  if (needsCable('sink')) missingCables.push('VB-CABLE');
  if (state.streamerMode && needsCable('stream')) missingCables.push(PAID_CABLES);

  const missingRoles = roles.filter(
    ({ role }) => ESSENTIAL_ROLES.includes(role) && !chosen[role],
  ).map(({ title }) => title);

  return { missingCables, missingRoles, isComplete: missingRoles.length === 0 };
}

export interface StreamFailure {
  title: string;
  detail: string | null;
}

export function readFailures(status: EngineStatus | null): StreamFailure[] {
  return (status?.streams ?? [])
    .filter((stream) => stream.health === 'failed')
    .map((stream) => ({
      title: DEVICE_ROLE_INFO.find(({ role }) => role === stream.role)?.title ?? stream.role,
      detail: stream.detail,
    }));
}

/** Mesma regra de `EngineStatus::is_audible`: o som dos programas chega a você. */
export function isAudible(status: EngineStatus | null): boolean {
  const isRunning = (role: DeviceRole) =>
    status?.streams.some((stream) => stream.role === role && stream.health === 'running') ?? false;
  return isRunning('sink') && isRunning('monitor');
}
