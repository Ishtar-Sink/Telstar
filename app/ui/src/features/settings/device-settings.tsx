import { Button, Disclosure } from '@ishtar-sink/vega';
import { Cable } from 'lucide-react';
import { useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { AudioDevice, DeviceRole, EngineStatus, MixerState } from '../../shared/contract';
import { PRODUCT_NAME } from '../../shared/product';
import { readDeviceRoles, suggestCables, type DeviceRoleInfo } from './device-roles';
import { DeviceSetting } from './device-setting';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';

interface DeviceSettingsProps {
  state: MixerState;
  devices: AudioDevice[];
  status: EngineStatus | null;
}

export function DeviceSettings({ state, devices, status }: DeviceSettingsProps) {
  const { execute } = useMixerActions();
  const { roles, chosen } = readDeviceRoles(state);
  const suggestions = suggestCables(devices, chosen, roles);
  const cables = roles.filter((info) => !info.isPhysical);
  const streamOf = (role: DeviceRole) => status?.streams.find((stream) => stream.role === role);
  // Só na abertura: consertar o último cabo não pode fechar a lista na cara da pessoa.
  const [showCables, setShowCables] = useState(() =>
    cables.some(({ role, isOptional }) => {
      const health = streamOf(role)?.health ?? 'unassigned';
      return health === 'failed' || (health === 'unassigned' && !isOptional);
    }),
  );

  async function applySuggestions() {
    for (const { role, device } of suggestions) await execute({ type: 'setDevice', role, device });
  }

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
        {roles.filter((info) => info.isPhysical).map(setting)}
      </SettingsGroup>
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
    </div>
  );
}
