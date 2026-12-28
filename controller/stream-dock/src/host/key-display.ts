import type { KeyImage, KeyVisual } from "../actions/action";
import type { HostCommand } from "./host-connection";

/** Aplica o visual das teclas e só envia ao host o que mudou. */
export class KeyDisplay {
  private readonly shown = new Map<string, KeyVisual>();

  constructor(
    private readonly send: (command: HostCommand) => void,
    private readonly loadImage: (image: KeyImage) => string,
  ) {}

  show(context: string, visual: KeyVisual): void {
    const previous = this.shown.get(context);
    this.shown.set(context, visual);
    if (!previous || previous.image !== visual.image) {
      // Imagem vazia devolve a do manifesto. Vai também na primeira vez, porque o host pode ter
      // guardado a imagem de uma execução anterior do plugin.
      const image = visual.image ? this.loadImage(visual.image) : "";
      this.send({ event: "setImage", context, payload: { image, target: 0 } });
    }
    if (previous?.state !== visual.state) {
      this.send({ event: "setState", context, payload: { state: visual.state } });
    }
    if (previous?.title !== visual.title) {
      this.send({ event: "setTitle", context, payload: { title: visual.title, target: 0 } });
    }
  }

  forget(context: string): void {
    this.shown.delete(context);
  }
}
