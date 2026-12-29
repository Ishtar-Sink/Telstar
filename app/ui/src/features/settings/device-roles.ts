import type { AudioDevice, DeviceRole, Devices } from '../../shared/contract';

export interface DeviceRoleInfo {
  role: DeviceRole;
  title: string;
  purpose: string;
  direction: AudioDevice['direction'];
  /** Dispositivo físico, e não um cabo virtual. */
  isPhysical?: boolean;
  /** O mixer funciona por inteiro sem ele. */
  isOptional?: boolean;
}

export const DEVICE_ROLE_INFO: readonly DeviceRoleInfo[] = [
  {
    role: 'sink',
    title: 'Som dos programas',
    purpose: 'Saída padrão do Windows, de onde o mixer capta cada programa.',
    direction: 'output',
  },
  {
    role: 'monitor',
    title: 'Caixas ou fone',
    purpose: 'Saída física da mixagem Você.',
    direction: 'output',
    isPhysical: true,
  },
  {
    role: 'stream',
    title: 'Som da live',
    purpose: 'Leva a mixagem Live até o OBS.',
    direction: 'output',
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
    purpose: 'Leva só a voz processada, sem o resto da mixagem Live.',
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

const CABLE_INPUTS: Partial<Record<DeviceRole, RegExp>> = {
  sink: /^CABLE Input/i,
  stream: /^(CABLE-A|Hi-?Fi Cable) Input/i,
  virtualMicrophone: /^CABLE-B Input/i,
};

export function findCable(devices: AudioDevice[], role: DeviceRole): AudioDevice | undefined {
  const pattern = CABLE_INPUTS[role];
  if (!pattern) return undefined;
  return devices.find((device) => device.direction === 'output' && pattern.test(device.name));
}

/** Cabos instalados que ainda não foram escolhidos para nada, no papel de costume. */
export function suggestCables(
  devices: AudioDevice[],
  chosen: Devices,
): { role: DeviceRole; device: string }[] {
  const used = new Set(Object.values(chosen));
  return DEVICE_ROLE_INFO.flatMap(({ role }) => {
    const cable = chosen[role] ? undefined : findCable(devices, role);
    return cable && !used.has(cable.id) ? [{ role, device: cable.id }] : [];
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
