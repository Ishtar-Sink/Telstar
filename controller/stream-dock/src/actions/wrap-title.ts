const MAX_COLUMNS = 10;
const MAX_LINES = 2;

/** Quebra um nome longo em poucas linhas curtas: a tela da tecla não quebra texto sozinha. */
export function wrapTitle(text: string): string {
  const lines: string[] = [];
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const last = lines.at(-1);
    if (last !== undefined && last.length + word.length < MAX_COLUMNS) {
      lines[lines.length - 1] = `${last} ${word}`;
    } else {
      lines.push(word);
    }
  }
  const visible = lines.slice(0, MAX_LINES).map(shortenLine);
  return visible.join("\n");
}

/** Corta o texto para caber numa linha da tecla. */
export function shortenLine(line: string): string {
  return line.length > MAX_COLUMNS ? `${line.slice(0, MAX_COLUMNS - 1)}…` : line;
}
