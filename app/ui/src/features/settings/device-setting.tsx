import { Badge, SelectField, type BadgeTone } from '@ishtar-sink/vega';

import { useMixerActions } from '../../shared/backend-context';
import type {
  AudioDevice,
  DeviceRole,
  Devices,
  StreamHealth,
  StreamStatus,
} from '../../shared/contract';
import { cableOutputName, conflictingRole, type DeviceRoleInfo } from './device-roles';
import styles from './settings.module.css';

const NONE = '';

const HEALTH: Record<StreamHealth, { label: string; tone: BadgeTone }> = {
  unassigned: { label: 'Não configurado', tone: 'neutral' },
  running: { label: 'Ativo', tone: 'success' },
  failed: { label: 'Com falha', tone: 'danger' },
};

/** Onde o outro lado do cabo é escolhido. */
const CABLE_USERS: Partial<Record<DeviceRole, string>> = {
  stream: 'No OBS',
  virtualMicrophone: 'No Discord e nos jogos',
};

interface DeviceSettingProps {
  info: DeviceRoleInfo;
  chosen: Devices;
  devices: AudioDevice[];
  status: StreamStatus | undefined;
}

export function DeviceSetting({ info, chosen, devices, status }: DeviceSettingProps) {
  const { execute } = useMixerActions();
  const { role } = info;
  const selected = chosen[role];
  const conflict = conflictingRole(chosen, role);
  const health = HEALTH[status?.health ?? 'unassigned'];

  return (
    <div className={styles.device}>
      <SelectField
        label={info.title}
        help={[info.purpose, usageHint(role, selected, devices)].filter(Boolean).join(' ')}
        error={
          conflict
            ? `“${conflict.title}” já usa este dispositivo. Selecione outro.`
            : (status?.detail ?? undefined)
        }
        options={deviceOptions(info, selected, devices)}
        value={selected ?? NONE}
        onChange={(device) =>
          void execute({ type: 'setDevice', role, device: device === NONE ? null : device })
        }
      />
      <Badge className={styles.health} tone={health.tone}>
        {health.label}
      </Badge>
    </div>
  );
}

function deviceOptions(info: DeviceRoleInfo, selected: string | null, devices: AudioDevice[]) {
  const options = devices
    .filter((device) => device.direction === info.direction)
    .map((device) => ({ value: device.id, label: device.name }));
  if (selected && !options.some((option) => option.value === selected)) {
    options.unshift({ value: selected, label: 'Dispositivo desconectado' });
  }
  return [{ value: NONE, label: 'Nenhum' }, ...options];
}

function usageHint(role: DeviceRole, selected: string | null, devices: AudioDevice[]) {
  const place = CABLE_USERS[role];
  const device = devices.find((candidate) => candidate.id === selected);
  // Aqui o programa toca no cabo, em vez de gravar dele.
  if (role === 'calls') {
    return device ? `No programa de chamada, selecione “${device.name}” como alto-falante.` : null;
  }
  const output = device && cableOutputName(device.name);
  return place && output ? `${place}, selecione “${output}”.` : null;
}
