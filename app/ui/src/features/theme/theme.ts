export type ThemeChoice = 'system' | 'light' | 'dark';

const STORAGE_KEY = 'mixer.theme';
const DARK_QUERY = '(prefers-color-scheme: dark)';

/** No navegador, `?tema=escuro` força um tema sem gravar a escolha. */
function fromAddress(): ThemeChoice | null {
  const theme = new URLSearchParams(window.location.search).get('tema');
  if (theme === 'claro') return 'light';
  return theme === 'escuro' ? 'dark' : null;
}

export function readThemeChoice(): ThemeChoice {
  const forced = fromAddress();
  if (forced) return forced;
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    return saved === 'light' || saved === 'dark' ? saved : 'system';
  } catch {
    return 'system';
  }
}

export function applyTheme(choice: ThemeChoice): void {
  const prefersDark = window.matchMedia(DARK_QUERY).matches;
  const resolved = choice === 'system' ? (prefersDark ? 'dark' : 'light') : choice;
  document.documentElement.dataset.theme = resolved;
}

export function saveThemeChoice(choice: ThemeChoice): void {
  try {
    if (choice === 'system') window.localStorage.removeItem(STORAGE_KEY);
    else window.localStorage.setItem(STORAGE_KEY, choice);
  } catch {
    // Sem armazenamento, a escolha vale só nesta sessão.
  }
  applyTheme(choice);
}

/** Acompanha a preferência do sistema enquanto o usuário não escolhe um tema. */
export function followSystemTheme(getChoice: () => ThemeChoice): () => void {
  const query = window.matchMedia(DARK_QUERY);
  const onChange = () => applyTheme(getChoice());
  query.addEventListener('change', onChange);
  return () => query.removeEventListener('change', onChange);
}
