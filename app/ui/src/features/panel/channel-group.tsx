import { useMixerActions } from '../../shared/backend-context';
import { FULL_LEVEL, type Channel } from '../../shared/contract';
import { ApplicationIcon } from '../applications/application-icon';
import type { ChannelApplication } from '../applications/group-applications';
import { ChannelIcon } from '../channels/channel-icon';
import { RESET_VOLUME } from '../fader/fader-steps';
import { applicationMeter, mixMeter } from '../meters/meter-painter';
import { isSilent } from '../mixer/mixes';
import styles from './panel.module.css';
import { VolumeRow } from './volume-row';

interface ChannelGroupProps {
  channel: Channel;
  applications: ChannelApplication[];
  /** O geral está mudo ou em 0%. */
  silenced: boolean;
}

/** Um canal, na mixagem do usuário, e os programas abertos nele. */
export function ChannelGroup({ channel, applications, silenced }: ChannelGroupProps) {
  const { execute } = useMixerActions();
  const { id, name, color } = channel;
  const level = channel.levels.monitor;

  return (
    <section className={styles.group} aria-label={name}>
      <VolumeRow
        icon={<ChannelIcon id={id} color={color} />}
        name={name}
        isTitle
        level={level}
        meter={mixMeter(id, 'monitor')}
        color={color}
        silenced={silenced}
        resetVolume={RESET_VOLUME}
        onVolumeChange={(volume) =>
          execute({ type: 'setVolume', target: id, mix: 'monitor', volume })
        }
        onMutedChange={(muted) => execute({ type: 'setMuted', target: id, mix: 'monitor', muted })}
        onLockedChange={(locked) =>
          void execute({ type: 'setVolumeLocked', target: id, mix: 'monitor', locked })
        }
      />
      <ul className={styles.applications}>
        {applications.map(({ executable, displayName, level: own }) => (
          <li key={executable}>
            <VolumeRow
              icon={<ApplicationIcon executable={executable} />}
              name={displayName}
              level={own}
              meter={applicationMeter(executable)}
              color={color}
              silenced={silenced || isSilent(level)}
              resetVolume={FULL_LEVEL.volume}
              onVolumeChange={(volume) =>
                execute({ type: 'setApplicationVolume', executable, volume })
              }
              onMutedChange={(muted) => execute({ type: 'setApplicationMuted', executable, muted })}
            />
          </li>
        ))}
      </ul>
    </section>
  );
}
