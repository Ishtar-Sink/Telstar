import { Button, Disclosure, Switch } from '@ishtar-sink/vega';
import { Cable } from 'lucide-react';
import { Fragment, useState, type ReactNode } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type {
  AudioDevice,
  DeviceRole,
  Devices,
  EngineStatus,
  MixerState,
  StreamStatus,
} from '../../shared/contract';
import { IS_LINUX } from '../../shared/platform';
import { PRODUCT_NAME } from '../../shared/product';
import { usesHeadphones } from '../surround/surround-output';
import { readDeviceRoles, suggestCables, type DeviceRoleInfo } from './device-roles';
import { DeviceSetting } from './device-setting';
import { OwnDevices } from './own-devices';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';

interface DeviceSettingsProps {
  state: MixerState;
  devices: AudioDevice[];
  status: EngineStatus | null;
}

export function DeviceSettings({ state, devices, status }: DeviceSettingsProps) {
  const { roles, chosen } = readDeviceRoles(state);
  const streamOf = (role: DeviceRole) => status?.streams.find((stream) => stream.role === role);

  const setting = (info: DeviceRoleInfo) => (
    <DeviceSetting
      key={info.role}
      info={info}
      chosen={chosen}
      devices={devices}
      status={streamOf(info.role)}
    />
  );

  return (
    <div className={styles.section}>
      <SettingsGroup title="Dispositivos físicos">
        {roles
          .filter((info) => info.isPhysical)
          .map((info) => (
            <Fragment key={info.role}>
              {setting(info)}
              {info.role === 'monitor' && !IS_LINUX ? <HeadphonesSetting state={state} devices={devices} /> : null}
            </Fragment>
          ))}
      </SettingsGroup>
      {IS_LINUX ? (
        <OwnDevices roles={roles} statusOf={streamOf} />
      ) : (
        <CableSettings
          roles={roles}
          chosen={chosen}
          devices={devices}
          statusOf={streamOf}
          setting={setting}
        />
      )}
    </div>
  );
}

interface CableSettingsProps {
  roles: readonly DeviceRoleInfo[];
  chosen: Devices;
  devices: AudioDevice[];
  statusOf: (role: DeviceRole) => StreamStatus | undefined;
  setting: (info: DeviceRoleInfo) => ReactNode;
}

function CableSettings({ roles, chosen, devices, statusOf, setting }: CableSettingsProps) {
  const { execute } = useMixerActions();
  const suggestions = suggestCables(devices, chosen, roles);
  const cables = roles.filter((info) => !info.isPhysical);
  // Só na abertura: consertar o último cabo não pode fechar a lista na cara da pessoa.
  const [showCables, setShowCables] = useState(() =>
    cables.some(({ role, isOptional }) => {
      const health = statusOf(role)?.health ?? 'unassigned';
      return health === 'failed' || (health === 'unassigned' && !isOptional);
    }),
  );

  async function applySuggestions() {
    for (const { role, device } of suggestions) await execute({ type: 'setDevice', role, device });
  }

  return (
    <SettingsGroup
      title="Cabos virtuais"
      help={`Transportam o áudio entre o ${PRODUCT_NAME} e os outros programas.`}
    >
      {suggestions.length > 0 ? (
        <Button block icon={<Cable size={16} />} onClick={() => void applySuggestions()}>
          Selecionar cabos automaticamente
        </Button>
      ) : null}
      <Disclosure title="Configuração dos cabos" open={showCables} onOpenChange={setShowCables}>
        <div className={styles.cables}>{cables.map(setting)}</div>
      </Disclosure>
    </SettingsGroup>
  );
}

/** Corrige o Windows, que pode informar um fone como caixa de som, e o contrário. */
function HeadphonesSetting({ state, devices }: Pick<DeviceSettingsProps, 'state' | 'devices'>) {
  const { execute } = useMixerActions();
  const monitor = devices.find(({ id }) => id === state.devices.monitor);
  if (!monitor) return null;

  return (
    <Switch
      label="Ouço por fone"
      help="Vale para a saída selecionada. O surround só funciona em fones."
      checked={usesHeadphones(state, monitor)}
      onCheckedChange={(enabled) =>
        void execute({ type: 'setHeadphones', device: monitor.id, enabled })
      }
    />
  );
}
