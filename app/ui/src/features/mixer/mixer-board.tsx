import { useMemo } from 'react';

import type { AudioApplication, MixerState } from '../../shared/contract';
import { groupApplications } from '../applications/group-applications';
import { applicationChannels, microphoneChannels } from '../channels/channel-order';
import { ApplicationStrip } from './application-strip';
import { MasterStrip } from './master-strip';
import { MicrophoneStrip } from './microphone-strip';
import styles from './mixer-board.module.css';

interface MixerBoardProps {
  state: MixerState;
  applications: AudioApplication[];
  onOpenEqualizer: (channel: string) => void;
  onOpenMicrophone: () => void;
}

/** Geral, canais de programas e microfone, em três grupos separados. */
export function MixerBoard({
  state,
  applications,
  onOpenEqualizer,
  onOpenMicrophone,
}: MixerBoardProps) {
  const groups = useMemo(() => groupApplications(applications, state), [applications, state]);
  const { channels, defaultChannel } = state;

  return (
    <div className={styles.root}>
      <MasterStrip levels={state.master} />
      <span className={styles.divider} aria-hidden="true" />
      {applicationChannels(channels).map((channel) => (
        <ApplicationStrip
          key={channel.id}
          channel={channel}
          channels={channels}
          master={state.master}
          applications={groups.get(channel.id) ?? []}
          isDefault={channel.id === defaultChannel}
          onOpenEqualizer={() => onOpenEqualizer(channel.id)}
        />
      ))}
      <span className={styles.divider} aria-hidden="true" />
      {microphoneChannels(channels).map((channel) => (
        <MicrophoneStrip
          key={channel.id}
          channel={channel}
          channels={channels}
          master={state.master}
          processing={state.microphone}
          onOpenEqualizer={() => onOpenEqualizer(channel.id)}
          onOpenSettings={onOpenMicrophone}
        />
      ))}
    </div>
  );
}
