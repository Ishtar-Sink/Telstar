import { useRef, useState, type DragEvent } from 'react';

const MIME = 'application/x-mixer-application';

export function startApplicationDrag(event: DragEvent, executable: string): void {
  event.dataTransfer.setData(MIME, executable);
  event.dataTransfer.effectAllowed = 'move';
}

/** Faz de um elemento um destino para programas arrastados. */
export function useApplicationDrop(onDrop: (executable: string) => void) {
  const [isOver, setOver] = useState(false);
  // `dragleave` também dispara ao passar de um filho para outro; só o saldo diz se saiu.
  const depth = useRef(0);
  const accepts = (event: DragEvent) => event.dataTransfer.types.includes(MIME);

  return {
    isOver,
    dropHandlers: {
      onDragEnter(event: DragEvent) {
        if (!accepts(event)) return;
        event.preventDefault();
        depth.current += 1;
        setOver(true);
      },
      onDragOver(event: DragEvent) {
        if (!accepts(event)) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = 'move';
      },
      onDragLeave(event: DragEvent) {
        if (!accepts(event)) return;
        depth.current = Math.max(0, depth.current - 1);
        if (depth.current === 0) setOver(false);
      },
      onDrop(event: DragEvent) {
        if (!accepts(event)) return;
        event.preventDefault();
        depth.current = 0;
        setOver(false);
        onDrop(event.dataTransfer.getData(MIME));
      },
    },
  };
}
