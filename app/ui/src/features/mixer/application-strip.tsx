import { useMixerActions } from '../../shared/backend-context';
import type { Channel, MixLevels } from '../../shared/contract';
import { useApplicationDrop } from '../applications/application-drag';
import { ApplicationList } from '../applications/application-list';
import type { ChannelApplication } from '../applications/group-applications';
import { ChannelMenu } from '../channels/channel-menu';
import { applicationChannels } from '../channels/channel-order';
import { EqualizerButton } from '../equalizer/equalizer-button';
import { Strip } from './strip';

interface ApplicationStripProps {
  channel: Channel;
  channels: Channel[];
  master: MixLevels;
  applications: ChannelApplication[];
  isDefault: boolean;
  onOpenEqualizer: () => void;
}

export function ApplicationStrip({
  channel,
  channels,
  master,
  applications,
  isDefault,
  onOpenEqualizer,
}: ApplicationStripProps) {
  const { execute } = useMixerActions();
  const { isOver, dropHandlers } = useApplicationDrop((executable) => {
    const isHere = applications.some((application) => application.executable === executable);
    if (!isHere) void execute({ type: 'routeApplication', executable, channel: channel.id });
  });

  return (
    <Strip
      target={channel.id}
      name={channel.name}
      color={channel.color}
      levels={channel.levels}
      master={master}
      locked={channel.locked}
      menu={
        <ChannelMenu
          channel={channel}
          channels={channels}
          isDefault={isDefault}
          onOpenSound={onOpenEqualizer}
        />
      }
      equalizer={<EqualizerButton channel={channel} onOpen={onOpenEqualizer} />}
      isDropTarget={isOver}
      {...dropHandlers}
    >
      <ApplicationList
        channel={channel}
        applications={applications}
        destinations={applicationChannels(channels)}
        receivesNew={isDefault}
      />
    </Strip>
  );
}
