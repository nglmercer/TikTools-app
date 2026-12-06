import type { ControlClient } from '@/shared/api/control-client.ts';

export interface PluginUiStylesResult {
  pluginId?: string;
  css?: string | null;
  fingerprint?: string | null;
}

export interface PluginScopedStyleController {
  refresh: () => Promise<void>;
  release: () => void;
}

interface PluginScopedStyleOptions {
  control: Pick<ControlClient, 'call'>;
  pluginId: () => string;
  enabled: () => boolean;
  document?: Document;
}

/// Host-rendered declarative UI shares the application document. The core
/// only serves artifacts whose installer-generated scope marker matches the
/// plugin exactly, so re-emitting the CSS here cannot widen it into a
/// document-wide plugin channel. Missing or pre-migration artifacts simply
/// render with the host's structural styles.
export function createPluginScopedStyles(options: PluginScopedStyleOptions): PluginScopedStyleController {
  const styleDocument = options.document ?? document;
  let element: HTMLStyleElement | undefined;
  let fingerprint = '';
  let request = 0;

  function remove(): void {
    element?.remove();
    element = undefined;
    fingerprint = '';
  }

  async function refresh(): Promise<void> {
    const generation = ++request;
    if (!options.enabled()) {
      remove();
      return;
    }
    const requestedPluginId = options.pluginId();
    try {
      const result = await options.control.call<PluginUiStylesResult>('plugins.ui.styles', { pluginId: requestedPluginId });
      if (generation !== request || requestedPluginId !== options.pluginId() || !options.enabled()) return;
      if (!result.css) {
        remove();
        return;
      }
      if (!element) element = styleDocument.createElement('style');
      element.dataset['pluginId'] = requestedPluginId;
      if (fingerprint !== (result.fingerprint ?? '') || element.textContent !== result.css) {
        element.textContent = result.css;
        fingerprint = result.fingerprint ?? '';
      }
      if (!element.isConnected) styleDocument.head.appendChild(element);
    } catch {
      if (generation === request) remove();
    }
  }

  return {
    refresh,
    release() {
      request += 1;
      remove();
    },
  };
}
