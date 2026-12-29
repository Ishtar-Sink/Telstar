import '@ishtar-sink/vega/tokens.css';
import '@ishtar-sink/vega/styles.css';
import './global.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { App } from './app';
import { applyTheme, readThemeChoice } from './features/theme/theme';
import { resolveBackend } from './shared/backend';
import { blockNativeContextMenu } from './shared/native-context-menu';
import { PRODUCT_NAME } from './shared/product';
import { currentWindowLabel } from './shared/window-label';

const label = currentWindowLabel();
document.title = PRODUCT_NAME;
document.documentElement.dataset.window = label;
// A sobreposição fica por cima de jogos, então é sempre escura.
applyTheme(label.startsWith('overlay') ? 'dark' : readThemeChoice());
blockNativeContextMenu();

const backend = await resolveBackend();
createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App label={label} backend={backend} />
  </StrictMode>,
);
