/**
 * Deterministic plugin fixtures for E2E specs: a SonicBoom-style server
 * plugin with connection + TTS pages, plus list/form page variants.
 */

import { PLUGIN_ID, PLUGIN_SOURCE } from '../../shared/index.ts';

export const SONICBOOM_ID = PLUGIN_ID.sonicboomServer;
export const SPEAK_ACTION = PLUGIN_ID.sonicboomServerSpeak;
export const OUTPUT_ACTION = 'sonicboom.server.set-output-device';
export const VOICES_SOURCE = PLUGIN_SOURCE.sonicboomVoices;
export const OUTPUTS_SOURCE = 'plugin-action-options:sonicboom.server.set-output-device:device';

const text = (def: string) => ({ default: def, i18key: '' });

export function sonicboomDescriptor(overrides: Record<string, unknown> = {}) {
  return {
    id: SONICBOOM_ID,
    source: 'user',
    name: text('SonicBoom Server'),
    version: '1.0.0',
    description: text('Local speech synthesis server.'),
    dependency: text('SonicBoom server binary.'),
    permissions: [],
    actionTypeIds: [SPEAK_ACTION, OUTPUT_ACTION],
    eventTypeIds: [],
    hasSettings: true,
    hasConnectionProbe: true,
    supportsTokenProvisioning: true,
    ...overrides,
  };
}

export function sonicboomStatus(overrides: Record<string, unknown> = {}) {
  return {
    // Only the SonicBoom package declares the guided service-info probe;
    // other fixtures built from this descriptor stay plain HTTP plugins.
    descriptor: sonicboomDescriptor({ guidedConnection: true }),
    installed: true,
    enabled: true,
    running: true,
    available: true,
    ...overrides,
  };
}

export function sonicboomConnectionPage() {
  return {
    id: 'connection',
    pluginId: SONICBOOM_ID,
    title: text('Connection'),
    icon: 'radio',
    sections: [{ kind: 'connection' }],
    source: { kind: 'plugin', pluginId: SONICBOOM_ID },
  };
}

export function sonicboomTtsPage() {
  return {
    id: 'tts',
    pluginId: SONICBOOM_ID,
    title: text('Text to Speech'),
    icon: 'voice',
    sections: [
      {
        kind: 'tts',
        title: text('Text to Speech'),
        actionType: SPEAK_ACTION,
        voicesFrom: VOICES_SOURCE,
        outputsFrom: OUTPUTS_SOURCE,
      },
    ],
    source: { kind: 'plugin', pluginId: SONICBOOM_ID },
  };
}

/**
 * Typed `ui` descriptor for a webview-mode page, as stamped by the host
 * snapshot (`pluginUis`). The legacy entry remains the compatibility
 * projection;
 * typed pages are first-class navigation entries too.
 */
export function sonicboomWebviewUi() {
  return {
    pluginId: SONICBOOM_ID,
    apiVersion: 1,
    mode: 'webview',
    entry: 'ui/dist/index.html',
    pages: [{ id: 'tts', title: text('Text to Speech'), icon: 'voice' }],
  };
}

/** Typed-only declarative page: no legacy schema-v3 compatibility entry. */
export function sonicboomDeclarativeUi() {
  return {
    pluginId: SONICBOOM_ID,
    apiVersion: 1,
    mode: 'declarative',
    pages: [{
      id: 'main',
      title: text('Twitch chat'),
      icon: 'chat',
      body: {
        type: 'stack',
        children: [{ type: 'text', text: text('Public Twitch chat is ready.') }],
      },
    }],
  };
}

export function listPage() {
  return {
    id: 'voices',
    pluginId: SONICBOOM_ID,
    title: text('Voices'),
    sections: [{ kind: 'list', title: text('Available voices'), optionsFrom: VOICES_SOURCE }],
    source: { kind: 'plugin', pluginId: SONICBOOM_ID },
  };
}

export function formPage() {
  return {
    id: 'settings',
    pluginId: SONICBOOM_ID,
    title: text('Server settings'),
    sections: [{ kind: 'form', title: text('Server settings') }],
    source: { kind: 'plugin', pluginId: SONICBOOM_ID },
  };
}

export function textPage() {
  return {
    id: 'about',
    pluginId: SONICBOOM_ID,
    title: text('About'),
    sections: [
      {
        kind: 'text',
        title: text('About this plugin'),
        text: text('SonicBoom renders chat to speech on this machine.'),
      },
    ],
    source: { kind: 'plugin', pluginId: SONICBOOM_ID },
  };
}

export function sonicboomSettings(overrides: Record<string, unknown> = {}) {
  return {
    schema: {
      type: 'object',
      properties: {
        serverUrl: { type: 'string', format: 'uri', default: 'http://127.0.0.1:17842' },
        apiToken: { type: 'string', secret: true },
      },
    },
    uiHints: {},
    values: { serverUrl: 'http://127.0.0.1:17842', apiToken: '' },
    ...overrides,
  };
}

export function voiceOptions() {
  return {
    options: [
      { value: 'M1', label: 'M1' },
      { value: 'F2', label: 'F2' },
      { value: 'N3', label: 'N3' },
    ],
    selected: null,
  };
}

export function outputOptions() {
  return {
    options: [
      { value: 'Speakers', label: 'Speakers' },
      { value: 'Headphones', label: 'Headphones' },
    ],
    selected: 'Speakers',
  };
}
