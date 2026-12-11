import { enableAutoUnmount } from '@vue/test-utils';
import { afterEach, describe, expect, test, vi } from 'vitest';

import type { BrokerBackend } from '@/entities/plugin/api/plugin-webview-host.ts';
import { createFakeControlClient, storePlugins } from '@/shared/lib/testing/fake-control-client.ts';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import PluginInlineFrame from '@/widgets/plugin-page/ui/PluginInlineFrame.vue';

const hostMock = vi.hoisted(() => ({
  dispose: vi.fn(),
  handleFrameMessage: vi.fn(),
}));

vi.mock('@/entities/plugin/api/plugin-webview-host.ts', () => ({
  PluginWebviewHost: class {
    dispose = hostMock.dispose;
    handleFrameMessage = hostMock.handleFrameMessage;
  },
}));

enableAutoUnmount(afterEach);

const backend: BrokerBackend = {
  getSettings: () => Promise.resolve({}),
  pickMedia: () => Promise.resolve(null),
  setSettings: () => Promise.resolve({}),
  executeAction: () => Promise.resolve(null),
  getOptions: () => Promise.resolve({ options: [], selected: null }),
  getLocale: () => Promise.resolve('en'),
  getTheme: () => Promise.resolve('dark'),
};

function mountFrame() {
  const control = createFakeControlClient(() => ({}));
  return mountWithPlugins(PluginInlineFrame, {
    props: {
      pluginId: 'tiktools.remote-control',
      src: 'http://127.0.0.1/__plugins/plugin/index.html',
      backend,
    },
    global: {
      plugins: storePlugins(control.client),
    },
  });
}

describe('PluginInlineFrame', () => {
  test('shows a loading state until the iframe finishes loading', async () => {
    const wrapper = mountFrame();

    expect(wrapper.text()).toContain('Loading plugin view…');
    expect(wrapper.get('iframe').attributes('style')).toContain('display: none');

    await wrapper.get('iframe').trigger('load');

    expect(wrapper.text()).not.toContain('Loading plugin view…');
    expect(wrapper.get('iframe').attributes('style') ?? '').not.toContain('display: none');
  });
});
