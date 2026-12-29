import { useId, type ReactNode } from 'react';

import styles from './settings.module.css';

interface SettingsGroupProps {
  title: string;
  help?: ReactNode;
  children: ReactNode;
}

/** Um assunto por cartão. O que depende de uma opção desligada não aparece. */
export function SettingsGroup({ title, help, children }: SettingsGroupProps) {
  const id = useId();
  return (
    <section className={styles.group} aria-labelledby={id}>
      <div>
        <h2 id={id} className={styles.groupTitle}>
          {title}
        </h2>
        {help ? <p className={styles.groupHelp}>{help}</p> : null}
      </div>
      {children}
    </section>
  );
}
