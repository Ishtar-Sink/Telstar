import type { MicrophoneProcessing } from '../../shared/contract';
import { useSettingsGroup } from '../settings/use-settings-group';

export function useMicrophoneProcessing(processing: MicrophoneProcessing) {
  return useSettingsGroup(processing, (settings) => ({ type: 'setMicrophoneProcessing', settings }));
}
