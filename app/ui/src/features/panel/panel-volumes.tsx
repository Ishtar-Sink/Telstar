import { useMemo } from 'react';

import { useMixerActions } from '../../shared/backend-context';
import {
  MASTER,
  type AudioApplication,
  type AudioDevice,
  type MixerState,
} from '../../shared/contract';
import { groupApplications } from '../applications/group-applications';
import { ChannelIcon } from '../channels/channel-icon';
import { applicationChannels } from '../channels/channel-order';
import { RESET_VOLUME } from '../fader/fader-steps';
import { mixMeter } from '../meters/meter-painter';
import { isSilent } from '../mixer/mixes';
import { ChannelGroup } from './channel-group';
import styles from './panel.module.css';
import { VolumeRow } from './volume-row';

interface PanelVolumesProps {
  state: MixerState;
  devices: AudioDevice[];
  applications: AudioApplication[];
}

/** O geral e, em seguida, os canais que têm algum programa aberto. */
export function PanelVolumes({ state, devices, applications }: PanelVolumesProps) {
  const { execute } = useMixerActions();
  const groups = useMemo(() => {
    const byChannel = groupApplications(applications, state);
    return applicationChannels(state.channels)
      .map((channel) => ({
        channel,
        open: (byChannel.get(channel.id) ?? []).filter(({ isOpen }) => isOpen),
      }))
      .filter(({ open }) => open.length > 0);
  }, [applications, state]);
  const master = state.master.monitor;
  const output = devices.find(({ id }) => id === state.devices.monitor);

  return (
    <>
      <section className={styles.group} aria-label="Geral">
        <VolumeRow
          icon={<ChannelIcon id={MASTER} />}
          name="Geral"
          detail={output?.name}
          isTitle
          level={master}
          meter={mixMeter(MASTER, 'monitor')}
          resetVolume={RESET_VOLUME}
          onVolumeChange={(volume) =>
            execute({ type: 'setVolume', target: MASTER, mix: 'monitor', volume })
          }
          onMutedChange={(muted) =>
            execute({ type: 'setMuted', target: MASTER, mix: 'monitor', muted })
          }
          onLockedChange={(locked) =>
            void execute({ type: 'setVolumeLocked', target: MASTER, mix: 'monitor', locked })
          }
        />
      </section>
      {groups.map(({ channel, open }) => (
        <ChannelGroup
          key={channel.id}
          channel={channel}
          applications={open}
          silenced={isSilent(master)}
        />
      ))}
      {groups.length === 0 ? (
        <p className={styles.empty}>Nenhum programa aberto nos canais.</p>
      ) : null}
    </>
  );
}
