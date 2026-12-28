export interface LatestSender<T> {
  push(value: T): void;
  isIdle(): boolean;
}

/**
 * Envia um valor por vez. O que chega durante um envio substitui o que esperava, então os
 * intermediários se perdem e o último sempre sai.
 */
export function createLatestSender<T>(
  send: (value: T) => Promise<unknown>,
  onIdle: () => void = () => {},
): LatestSender<T> {
  let busy = false;
  let waiting: { value: T } | null = null;

  async function drain(first: T) {
    busy = true;
    let next: { value: T } | null = { value: first };
    while (next) {
      try {
        await send(next.value);
      } catch {
        // Quem envia já avisou o erro; aqui só importa seguir para o último valor.
      }
      next = waiting;
      waiting = null;
    }
    busy = false;
    onIdle();
  }

  return {
    push(value) {
      if (busy) waiting = { value };
      else void drain(value);
    },
    isIdle: () => !busy,
  };
}
