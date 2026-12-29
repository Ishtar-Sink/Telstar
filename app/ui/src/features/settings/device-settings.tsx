import { Button, Disclosure } from '@ishtar-sink/vega';
import { Cable } from 'lucide-react';
import { useState } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import type { AudioDevice, DeviceRole, Devices, EngineStatus } from '../../shared/contract';
import { PRODUCT_NAME } from '../../shared/product';
import { DEVICE_ROLE_INFO, suggestCables, type DeviceRoleInfo } from './device-roles';
import { DeviceSetting } from './device-setting';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';

interface DeviceSettingsProps {
  chosen: Devices;
  devices: AudioDevice[];
  status: EngineStatus | null;
}

export function DeviceSettings({ chosen, devices, status }: DeviceSettingsProps) {
  const { execute } = useMixerActions();
  const suggestions = suggestCables(devices, chosen);
  const cables = DEVICE_ROLE_INFO.filter((info) => !info.isPhysical);
  const streamOf = (role: DeviceRole) => status?.streams.find((stream) => stream.role === role);
  // Só na abertura: consertar o último cabo não pode fechar a lista na cara da pessoa.
  const [showCables, setShowCables] = useState(() =>
    cables.some(({ role }) => streamOf(role)?.health !== 'running'),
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
      <SettingsGroup title="Seus aparelhos">
        {DEVICE_ROLE_INFO.filter((info) => info.isPhysical).map(setting)}
      </SettingsGroup>
      <SettingsGroup
        title="Cabos virtuais"
        help={`Ligam o ${PRODUCT_NAME} aos outros programas. Com tudo funcionando, não precisa mexer aqui.`}
      >
        {suggestions.length > 0 ? (
          <Button block icon={<Cable size={16} />} onClick={() => void applySuggestions()}>
            Escolher os cabos por mim
          </Button>
        ) : null}
        <Disclosure title="Ver os cabos" open={showCables} onOpenChange={setShowCables}>
          <div className={styles.cables}>{cables.map(setting)}</div>
        </Disclosure>
      </SettingsGroup>
    </div>
  );
}
