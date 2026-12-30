import type { DeviceRole, StreamStatus } from '../../shared/contract';
import { PRODUCT_NAME } from '../../shared/product';
import type { DeviceRoleInfo } from './device-roles';
import { HealthBadge } from './health-badge';
import { SettingsGroup } from './settings-group';
import styles from './settings.module.css';

/** Os mesmos nomes que o motor dá aos dispositivos dele, e onde cada um é selecionado. */
const OWN_DEVICES: Partial<Record<DeviceRole, { name: string; usage: string }>> = {
  sink: {
    name: PRODUCT_NAME,
    usage: 'Saída de som dos programas, de onde o mixer capta cada um.',
  },
  stream: {
    name: `${PRODUCT_NAME} Live`,
    usage: 'Mixagem Live. No OBS, selecione em “Captura de entrada de áudio”.',
  },
  virtualMicrophone: {
    name: `${PRODUCT_NAME} Microfone`,
    usage: 'Voz processada. Selecione como microfone no Discord e nos jogos.',
  },
};

interface OwnDevicesProps {
  roles: readonly DeviceRoleInfo[];
  statusOf: (role: DeviceRole) => StreamStatus | undefined;
}

/** Os dispositivos que o próprio app cria: não há o que escolher, só onde usar. */
export function OwnDevices({ roles, statusOf }: OwnDevicesProps) {
  return (
    <SettingsGroup
      title="Dispositivos virtuais"
      help={`Criados pelo ${PRODUCT_NAME} enquanto ele está aberto.`}
    >
      {roles.map(({ role }) => {
        const device = OWN_DEVICES[role];
        const status = statusOf(role);
        return device ? (
          <div key={role} className={styles.device}>
            <strong>{device.name}</strong>
            <p className={styles.groupHelp}>{status?.detail ?? device.usage}</p>
            <HealthBadge status={status} />
          </div>
        ) : null;
      })}
    </SettingsGroup>
  );
}
