import { createLatestSender } from './latest-sender';

function deferredSend() {
  const finish: (() => void)[] = [];
  const fail: (() => void)[] = [];
  const send = vi.fn(
    (_value: number) =>
      new Promise<void>((resolve, reject) => {
        finish.push(resolve);
        fail.push(() => reject(new Error('falhou')));
      }),
  );
  return { send, finish, fail };
}

const settle = () => new Promise((resolve) => setTimeout(resolve));

describe('createLatestSender', () => {
  it('mantém um envio por vez e sempre manda o último valor', async () => {
    const { send, finish } = deferredSend();
    const sender = createLatestSender(send);
    [1, 2, 3, 4].forEach((value) => sender.push(value));
    expect(send.mock.calls).toEqual([[1]]);

    finish[0]!();
    await settle();
    expect(send.mock.calls).toEqual([[1], [4]]);

    finish[1]!();
    await settle();
    expect(send).toHaveBeenCalledTimes(2);
    expect(sender.isIdle()).toBe(true);
  });

  it('segue para o último valor depois de uma falha', async () => {
    const { send, fail } = deferredSend();
    const sender = createLatestSender(send);
    sender.push(1);
    sender.push(2);
    fail[0]!();
    await settle();
    expect(send).toHaveBeenLastCalledWith(2);
  });
});
