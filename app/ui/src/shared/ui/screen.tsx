import { IconButton } from '@ishtar-sink/vega';
import { ArrowLeft } from 'lucide-react';
import { useEffect, useRef, type ReactNode } from 'react';

import styles from './screen.module.css';

interface ScreenProps {
  title: string;
  /** Coluna estreita, para formulários. */
  narrow?: boolean;
  /** Ao lado do título. */
  aside?: ReactNode;
  onBack: () => void;
  children: ReactNode;
}

/** Tela que ocupa a janela no lugar do mixer, com o conteúdo no centro. */
export function Screen({ title, narrow = false, aside, onBack, children }: ScreenProps) {
  const heading = useRef<HTMLHeadingElement>(null);
  // O botão que abriu a tela some com o mixer; sem isto, o teclado perderia o lugar.
  useEffect(() => heading.current?.focus(), []);

  return (
    <div className={narrow ? `${styles.root} ${styles.narrow}` : styles.root}>
      <header className={styles.header}>
        <IconButton
          aria-label="Voltar ao mixer"
          title="Voltar ao mixer"
          icon={<ArrowLeft size={20} />}
          onClick={onBack}
        />
        <h1 ref={heading} tabIndex={-1} className={styles.title}>
          {title}
        </h1>
        {aside}
      </header>
      <main className={styles.content}>{children}</main>
    </div>
  );
}
