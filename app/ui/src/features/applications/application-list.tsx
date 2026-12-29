import { Badge } from '@ishtar-sink/vega';

import type { Channel } from '../../shared/contract';
import { ApplicationChip } from './application-chip';
import styles from './application-list.module.css';
import type { ChannelApplication } from './group-applications';

interface ApplicationListProps {
  channel: Channel;
  applications: ChannelApplication[];
  destinations: Channel[];
  receivesNew: boolean;
}

export function ApplicationList({ channel, applications, destinations, receivesNew }: ApplicationListProps) {
  return (
    <section className={styles.root} aria-label={`Programas em ${channel.name}`}>
      <h3 className={styles.title}>
        Programas
        {receivesNew ? <Badge title="Programas novos entram neste canal">Padrão</Badge> : null}
      </h3>
      {applications.length > 0 ? (
        <ul className={styles.list}>
          {applications.map((application) => (
            <li key={application.executable} className={styles.item}>
              <ApplicationChip
                application={application}
                channelId={channel.id}
                destinations={destinations}
              />
            </li>
          ))}
        </ul>
      ) : (
        <p className={styles.empty}>Arraste um programa para este canal</p>
      )}
    </section>
  );
}
