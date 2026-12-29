import type { MenuItem } from '@ishtar-sink/vega';
import { useEffect, useLayoutEffect, useRef, useState, type MouseEvent } from 'react';

import styles from './context-menu.module.css';

interface Point {
  x: number;
  y: number;
}

interface ContextMenuProps {
  label: string;
  items: readonly MenuItem[];
  at: Point;
  onClose: () => void;
}

/** Menu do botão direito. O elemento recebe `onContextMenu` e mostra `menu` ao lado dele. */
export function useContextMenu(label: string, items: readonly MenuItem[]) {
  const [at, setAt] = useState<Point | null>(null);
  /** Quem tinha o foco antes de o menu abrir. */
  const origin = useRef<HTMLElement | null>(null);

  function onContextMenu(event: MouseEvent<HTMLElement>) {
    if (items.length === 0) return;
    event.preventDefault();
    origin.current = event.currentTarget;
    setAt({ x: event.clientX, y: event.clientY });
  }

  function close() {
    setAt(null);
    origin.current?.focus();
  }

  const menu = at ? <ContextMenu label={label} items={items} at={at} onClose={close} /> : null;
  return { onContextMenu, menu };
}

function ContextMenu({ label, items, at, onClose }: ContextMenuProps) {
  const root = useRef<HTMLDivElement>(null);
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  });

  // Perto da borda, o menu recua para caber na janela.
  useLayoutEffect(() => {
    const element = root.current!;
    const { width, height } = element.getBoundingClientRect();
    element.style.left = `${Math.max(0, Math.min(at.x, window.innerWidth - width))}px`;
    element.style.top = `${Math.max(0, Math.min(at.y, window.innerHeight - height))}px`;
    element.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }, [at]);

  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) close.current();
    };
    // Na captura, para o Esc fechar só o menu, e não também o painel.
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' && event.key !== 'Tab') return;
      event.preventDefault();
      event.stopPropagation();
      close.current();
    };
    const onLeave = () => close.current();
    document.addEventListener('pointerdown', onPointerDown, true);
    document.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('blur', onLeave);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      document.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('blur', onLeave);
    };
  }, []);

  return (
    <div ref={root} className={styles.menu} role="menu" aria-label={label}>
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="menuitem"
          className={styles.item}
          onClick={() => {
            onClose();
            item.onSelect?.();
          }}
        >
          <span className={styles.icon} aria-hidden="true">
            {item.icon}
          </span>
          {item.label}
        </button>
      ))}
    </div>
  );
}
