import { Switch } from '@ishtar-sink/vega';

import type { Channel, MicrophoneProcessing } from '../../shared/contract';
import { ChannelMenu } from '../channels/channel-menu';
import { useMicrophoneProcessing } from '../settings/use-microphone-processing';
import { Strip } from './strip';

interface MicrophoneStripProps {
  channel: Channel;
  channels: Channel[];
  processing: MicrophoneProcessing;
}

export function MicrophoneStrip({ channel, channels, processing }: MicrophoneStripProps) {
  const { settings, update } = useMicrophoneProcessing(processing);

  return (
    <Strip
      target={channel.id}
      name={channel.name}
      color={channel.color}
      levels={channel.levels}
      menu={<ChannelMenu channel={channel} channels={channels} isDefault={false} />}
    >
      <Switch
        label="Tirar ruído"
        checked={settings.noiseSuppression}
        onCheckedChange={(noiseSuppression) => update({ noiseSuppression })}
      />
      <Switch
        label="Silenciar entre falas"
        checked={settings.gateEnabled}
        onCheckedChange={(gateEnabled) => update({ gateEnabled })}
      />
    </Strip>
  );
}
