import { Switch } from '@ishtar-sink/vega';
import { AudioLines } from 'lucide-react';

import type { Channel, MicrophoneProcessing, Mix, MixLevels } from '../../shared/contract';
import { ChannelMenu } from '../channels/channel-menu';
import { EqualizerButton } from '../equalizer/equalizer-button';
import { useMicrophoneProcessing } from '../microphone/use-microphone-processing';
import styles from './microphone-strip.module.css';
import { Strip } from './strip';

interface MicrophoneStripProps {
  channel: Channel;
  channels: Channel[];
  mixes: readonly Mix[];
  /** Ausente quando o geral não age sobre o microfone. */
  master?: MixLevels;
  processing: MicrophoneProcessing;
  onOpenEqualizer: () => void;
  onOpenSettings: () => void;
}

export function MicrophoneStrip({
  channel,
  channels,
  mixes,
  master,
  processing,
  onOpenEqualizer,
  onOpenSettings,
}: MicrophoneStripProps) {
  const { settings, update } = useMicrophoneProcessing(processing);

  return (
    <Strip
      target={channel.id}
      name={channel.name}
      color={channel.color}
      levels={channel.levels}
      mixes={mixes}
      master={master}
      menu={
        <ChannelMenu
          channel={channel}
          channels={channels}
          mixes={mixes}
          isDefault={false}
          onOpenSound={onOpenEqualizer}
        />
      }
      equalizer={<EqualizerButton channel={channel} onOpen={onOpenEqualizer} />}
    >
      <Switch
        label="Reduzir ruído"
        checked={settings.noiseSuppression}
        onCheckedChange={(noiseSuppression) => update({ noiseSuppression })}
      />
      <Switch
        label="Silenciar entre falas"
        checked={settings.gateEnabled}
        onCheckedChange={(gateEnabled) => update({ gateEnabled })}
      />
      <button type="button" className={styles.adjust} onClick={onOpenSettings}>
        <AudioLines size={16} aria-hidden="true" />
        Ajustar e testar
      </button>
    </Strip>
  );
}
