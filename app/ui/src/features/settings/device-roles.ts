import type { AudioDevice, DeviceRole, Devices, MixerState } from '../../shared/contract';

export interface DeviceRoleInfo {
  role: DeviceRole;
  title: string;
  purpose: string;
  direction: AudioDevice['direction'];
  /** Dispositivo físico, e não um cabo virtual. */
  isPhysical?: boolean;
  /** O mixer funciona por inteiro sem ele. */
  isOptional?: boolean;
  /** Sem uso fora do modo streamer. */
  isStreamerOnly?: boolean;
}

export const DEVICE_ROLE_INFO: readonly DeviceRoleInfo[] = [
  {
    role: 'sink',
    title: 'Som dos programas',
    purpose: 'Saída padrão do sistema, de onde o mixer capta cada programa.',
    direction: 'output',
  },
  {
    role: 'monitor',
    title: 'Caixas ou fone',
    purpose: 'Saída física por onde você ouve.',
    direction: 'output',
    isPhysical: true,
  },
  {
    role: 'stream',
    title: 'Som da live',
    purpose: 'Leva a mixagem Live até o OBS.',
    direction: 'output',
    isStreamerOnly: true,
  },
  {
    role: 'microphone',
    title: 'Microfone',
    purpose: 'Entrada física captada pelo mixer.',
    direction: 'input',
    isPhysical: true,
  },
  {
    role: 'virtualMicrophone',
    title: 'Microfone tratado',
    purpose: 'Leva só a voz processada para os outros programas.',
    direction: 'output',
    isOptional: true,
  },
  {
    role: 'calls',
    title: 'Entrada de chamadas',
    purpose:
      'Recebe o som de chamadas que não chega pela saída padrão, como as do Teams. Vira “Chamadas” no mixer.',
    direction: 'output',
    isOptional: true,
  },
];

/** Os papéis e as escolhas que valem no modo atual. */
export function readDeviceRoles({ streamerMode, devices }: MixerState) {
  return {
    roles: DEVICE_ROLE_INFO.filter(({ isStreamerOnly }) => streamerMode || !isStreamerOnly),
    chosen: streamerMode ? devices : { ...devices, stream: null },
  };
}

const CABLE_A = /^CABLE-A Input/i;
const CABLE_B = /^CABLE-B Input/i;
const HIFI_CABLE = /^Hi-?Fi Cable Input/i;

/** Cabos que servem a cada papel, do preferido ao último. */
const CABLE_INPUTS: Partial<Record<DeviceRole, readonly RegExp[]>> = {
  sink: [/^CABLE Input/i],
  stream: [CABLE_A, HIFI_CABLE],
  virtualMicrophone: [CABLE_B, HIFI_CABLE, CABLE_A],
};

/** Um cabo instalado para o papel, fora os que já estão em uso. */
export function findCable(
  devices: AudioDevice[],
  role: DeviceRole,
  used: ReadonlySet<string | null> = new Set(),
): AudioDevice | undefined {
  const free = devices.filter(({ id, direction }) => direction === 'output' && !used.has(id));
  for (const pattern of CABLE_INPUTS[role] ?? []) {
    const cable = free.find(({ name }) => pattern.test(name));
    if (cable) return cable;
  }
  return undefined;
}

/** Cabos instalados que ainda não foram escolhidos para nada, no papel de costume. */
export function suggestCables(
  devices: AudioDevice[],
  chosen: Devices,
  roles: readonly DeviceRoleInfo[],
): { role: DeviceRole; device: string }[] {
  const used = new Set(Object.values(chosen));
  return roles.flatMap(({ role }) => {
    const cable = chosen[role] ? undefined : findCable(devices, role, used);
    if (!cable) return [];
    used.add(cable.id);
    return [{ role, device: cable.id }];
  });
}

/** Lado do cabo que aparece como microfone: é o que se escolhe no OBS ou no Discord. */
export function cableOutputName(inputName: string): string | null {
  const match = /^(CABLE(?:-\w+)?|Hi-?Fi Cable) Input/i.exec(inputName);
  return match ? `${match[1]} Output` : null;
}

/** Outro papel que já usa o mesmo dispositivo; dois papéis na mesma saída misturam os sons. */
export function conflictingRole(devices: Devices, role: DeviceRole): DeviceRoleInfo | undefined {
  const id = devices[role];
  if (!id) return undefined;
  return DEVICE_ROLE_INFO.find((other) => other.role !== role && devices[other.role] === id);
}
