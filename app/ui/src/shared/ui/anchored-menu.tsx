import { MenuButton, type MenuButtonProps } from '@ishtar-sink/vega';

import styles from './anchored-menu.module.css';

/** `MenuButton` da Vega que não é cortado pela rolagem das faixas nem da lista de programas. */
export function AnchoredMenu({ className, ...rest }: Omit<MenuButtonProps, 'menuClassName'>) {
  return (
    <MenuButton
      {...rest}
      className={[styles.root, className].filter(Boolean).join(' ')}
      menuClassName={styles.menu}
    />
  );
}
