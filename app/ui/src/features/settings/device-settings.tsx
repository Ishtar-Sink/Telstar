import { Button } from '@ishtar-sink/vega';
import { Cable } from 'lucide-react';

import { useMixerActions } from '../../shared/backend-context';
import type { AudioDevice, Devices, EngineStatus } from '../../shared/contract';
import { DEVICE_ROLE_INFO, suggestCables } from './device-roles';
import { DeviceSetting } from './device-setting';
import styles from './settings.module.css';

interface DeviceSettingsProps {
  chosen: Devices;
  devices: AudioDevice[];
  status: EngineStatus | null;
}

export function DeviceSettings({ chosen, devices, status }: DeviceSettingsProps) {
  const { execute } = useMixerActions();
  const suggestions = suggestCables(devices, chosen);

  async function applySuggestions() {
    for (const { role, device } of suggestions) await execute({ type: 'setDevice', role, device });
  }

  return (
    <div className={styles.section}>
      {suggestions.length > 0 ? (
        <Button block icon={<Cable size={16} />} onClick={() => void applySuggestions()}>
          Escolher os cabos por mim
        </Button>
      ) : null}
      {DEVICE_ROLE_INFO.map((info) => (
        <DeviceSetting
          key={info.role}
          info={info}
          chosen={chosen}
          devices={devices}
          status={status?.streams.find((stream) => stream.role === info.role)}
        />
      ))}
    </div>
  );
}
