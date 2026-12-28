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

  const choose = useCallback((next: ThemeChoice) => {
    saveThemeChoice(next);
    setChoice(next);
  }, []);

  return { choice, choose };
}
