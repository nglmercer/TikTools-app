/** URL and window lifecycle for plugin UI frames. */

declare global {
  interface Window {
    /** Playwright/test override for the plugin UI asset base; unset in production. */
    __TIKTOOLS_PLUGIN_UI_BASE__?: string;
  }
}

const UI_ID_PATTERN = /^[A-Za-z_][A-Za-z0-9._-]{0,127}$/;

// WebView2 cannot navigate to a custom scheme directly: wry registers it as a
// WebResourceRequested filter for `http://<scheme>.<host>/...` (see
// `custom_protocol_workaround`). The Rust side accepts both spellings, so only
// the iframe URL needs the rewrite on Windows.
const WINDOWS_PLUGIN_HOST = 'tiktools-plugin.app';

function needsWebView2Rewrite(): boolean {
  return typeof navigator !== 'undefined' && /Windows/i.test(navigator.userAgent ?? '');
}

const UI_ENTRY_PATTERN = /^[A-Za-z0-9_-][A-Za-z0-9._-]*\.html$/;

export function pluginUiUrl(pluginId: string, entry: string, pageId: string): string | null {
  if (!UI_ID_PATTERN.test(pluginId)) return null;
  if (entry.includes('\\') || entry.includes('\0')) return null;
  const segments = entry.split('/');
  if (segments.some((segment) => segment === '' || segment === '.' || segment === '..')) {
    return null;
  }
  const file = segments[segments.length - 1] ?? '';
  if (file.length > 128 || !UI_ENTRY_PATTERN.test(file)) return null;
  const page = pageId.trim();
  if (!UI_ID_PATTERN.test(page)) return null;
  const localBase = typeof document === 'undefined' ? null : document.querySelector('meta[name="tiktools-plugin-assets"]')?.getAttribute('content');
  const override = localBase ?? (typeof window === 'undefined' ? undefined : window.__TIKTOOLS_PLUGIN_UI_BASE__);
  if (typeof override === 'string' && override.length > 0) {
    const base = override.endsWith('/') ? override : `${override}/`;
    return `${base}${pluginId}/${file}#page=${encodeURIComponent(page)}`;
  }
  if (!isDesktopHost()) return null;
  const url = `tiktools-plugin://app/${pluginId}/${file}#page=${encodeURIComponent(page)}`;
  return needsWebView2Rewrite()
    ? url.replace('tiktools-plugin://app/', `http://${WINDOWS_PLUGIN_HOST}/`)
    : url;
}

export function isDesktopHost(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.ipc?.postMessage === 'function'
  );
}

export function openPluginUi(pluginId: string, pageId: string): boolean {
  if (!isDesktopHost()) return false;
  window.ipc?.postMessage(JSON.stringify({ type: 'plugin-ui-open', pluginId, pageId }));
  return true;
}

export function closePluginUi(pluginId: string, pageId: string): boolean {
  if (!isDesktopHost()) return false;
  window.ipc?.postMessage(JSON.stringify({ type: 'plugin-ui-close', pluginId, pageId }));
  return true;
}

/** Reloads an already-open plugin window in place, e.g. after staging new UI assets. */
export function reloadPluginUi(pluginId: string, pageId: string): boolean {
  if (!isDesktopHost()) return false;
  window.ipc?.postMessage(JSON.stringify({ type: 'plugin-ui-reload', pluginId, pageId }));
  return true;
}
