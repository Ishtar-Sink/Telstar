import {
  AudioLines,
  Bell,
  Gamepad2,
  MessageCircle,
  Mic,
  Music,
  Shapes,
  SlidersVertical,
  type LucideIcon,
} from 'lucide-react';

import { inkOn } from '../../shared/color';
import { MASTER } from '../../shared/contract';
import styles from './channel-icon.module.css';

const ICONS: Record<string, LucideIcon> = {
  [MASTER]: SlidersVertical,
  game: Gamepad2,
  chat: MessageCircle,
  media: Music,
  aux: Shapes,
  system: Bell,
  mic: Mic,
};

/** Sem cor, usa a da marca: é o caso do geral. */
export function ChannelIcon({ id, color }: { id: string; color?: string }) {
  const Icon = ICONS[id] ?? AudioLines;
  return (
    <span
      className={styles.root}
      style={color ? { background: color, color: inkOn(color) } : undefined}
      aria-hidden="true"
    >
      <Icon size={16} />
    </span>
  );
}
