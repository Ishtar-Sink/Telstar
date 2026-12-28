// O menu de contexto do navegador (Voltar, Atualizar, Imprimir) não faz sentido num app:
// ele só aparece onde a pessoa digita, para recortar, copiar e colar.
const TEXT_ENTRY_SELECTOR = 'input:not([type="range"]):not([type="color"]):not([type="checkbox"]):not([type="radio"]), textarea, [contenteditable="true"]';

/** Diz se o menu do navegador deve abrir para o elemento clicado. */
export function allowsNativeContextMenu(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(TEXT_ENTRY_SELECTOR) !== null;
}

/** Bloqueia o menu de contexto do navegador na janela; devolve a função que desfaz. */
export function blockNativeContextMenu(target: Window = window): () => void {
  const onContextMenu = (event: MouseEvent) => {
    if (!allowsNativeContextMenu(event.target)) event.preventDefault();
  };
  target.addEventListener('contextmenu', onContextMenu);
  return () => target.removeEventListener('contextmenu', onContextMenu);
}
