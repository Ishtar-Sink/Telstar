import { useCallback, useEffect, useState } from 'react';

import { applyTheme, followSystemTheme, readThemeChoice, saveThemeChoice, type ThemeChoice } from './theme';

export interface ThemeControl {
  choice: ThemeChoice;
  choose: (choice: ThemeChoice) => void;
}

export function useTheme(): ThemeControl {
  const [choice, setChoice] = useState(readThemeChoice);

  useEffect(() => {
    applyTheme(choice);
    return followSystemTheme(() => choice);
  }, [choice]);

  useEffect(() => {
    // Só chega quando outra janela do app trocou o tema.
    const onStorage = () => setChoice(readThemeChoice());
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, []);

  const choose = useCallback((next: ThemeChoice) => {
    saveThemeChoice(next);
    setChoice(next);
  }, []);

  return { choice, choose };
}
