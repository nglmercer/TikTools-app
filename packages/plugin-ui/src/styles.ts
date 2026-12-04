import { PLUGIN_UI_UTILITY_CSS } from './utility.generated.ts';

const PLUGIN_UI_TOKEN_CSS = `:root {
  --tk-accent: #6366f1;
  --tk-accent-text: #ffffff;
  --tk-border: #2b3247;
  --tk-field: #121622;
  --tk-text: #e8ebf3;
  --tk-muted: #9aa3b8;
  --tk-danger: #e5484d;
  --tk-bg: #0b0e17;
  --tk-surface: rgba(18, 22, 34, 0.6);
  --tk-thumb: #f4f6fb;
  color-scheme: dark;
}
:root[data-theme='light'] {
  --tk-border: #d4d9e5;
  --tk-field: #ffffff;
  --tk-text: #1a1f2e;
  --tk-muted: #5a6478;
  --tk-bg: #f5f6f8;
  --tk-surface: rgba(255, 255, 255, 0.75);
  --tk-thumb: #ffffff;
  color-scheme: light;
}`;

/** Injects the Rust-compiled utility stylesheet once into the isolated plugin
 * document. The kit and tour share the same artifact so neither needs a
 * hand-written component stylesheet or network access. */
export function ensurePluginUiUtilityStyles(): void {
  if (document.getElementById('tiktools-plugin-ui-utilitycss')) return;
  const style = document.createElement('style');
  style.id = 'tiktools-plugin-ui-utilitycss';
  style.textContent = `${PLUGIN_UI_TOKEN_CSS}\n${PLUGIN_UI_UTILITY_CSS}`;
  document.head.append(style);
}
