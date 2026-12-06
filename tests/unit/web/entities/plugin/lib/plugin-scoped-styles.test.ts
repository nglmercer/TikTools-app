import { afterEach, describe, expect, test } from 'vitest';

import { createPluginScopedStyles } from '@/entities/plugin/lib/plugin-scoped-styles.ts';
import { createFakeControlClient } from '@/shared/lib/testing/fake-control-client.ts';
import { RPC } from '../../../../../shared/index.ts';

afterEach(() => {
  document.head.querySelectorAll('style[data-plugin-id]').forEach((element) => element.remove());
});

describe('createPluginScopedStyles', () => {
  test('installs, refreshes and releases one scoped stylesheet', async () => {
    const responses = [
      { pluginId: 'demo', css: '[data-plugin-scope="demo"] .flex{display:flex;}', fingerprint: 'one' },
      { pluginId: 'demo', css: '[data-plugin-scope="demo"] .grid{display:grid;}', fingerprint: 'two' },
    ];
    const { client, calls } = createFakeControlClient((method) =>
      method === RPC.pluginUiStyles ? responses.shift() ?? responses.at(-1) ?? { css: null } : {},
    );
    const styles = createPluginScopedStyles({
      control: client,
      pluginId: () => 'demo',
      enabled: () => true,
    });

    await styles.refresh();
    const element = document.head.querySelector('style[data-plugin-id="demo"]');
    expect(element?.textContent).toContain('.flex');
    expect(calls).toEqual([{ method: RPC.pluginUiStyles, params: { pluginId: 'demo' } }]);

    await styles.refresh();
    expect(document.head.querySelectorAll('style[data-plugin-id="demo"]')).toHaveLength(1);
    expect(element?.textContent).toContain('.grid');

    styles.release();
    expect(document.head.querySelector('style[data-plugin-id="demo"]')).toBeNull();
  });

  test('does not install absent or disabled artifacts', async () => {
    const { client } = createFakeControlClient(() => ({ pluginId: 'demo', css: null, fingerprint: null }));
    let enabled = false;
    const styles = createPluginScopedStyles({
      control: client,
      pluginId: () => 'demo',
      enabled: () => enabled,
    });

    await styles.refresh();
    enabled = true;
    await styles.refresh();

    expect(document.head.querySelector('style[data-plugin-id="demo"]')).toBeNull();
  });
});
