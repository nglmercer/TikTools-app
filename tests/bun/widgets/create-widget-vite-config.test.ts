import { describe, expect, test } from 'bun:test';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { GATEWAY_WIDGET_KINDS } from '../../../scripts/lib/gateway-widgets.ts';
import { createWidgetViteConfig } from '../../../src/widgets/create-widget-vite-config.ts';

const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');

describe('createWidgetViteConfig', () => {
  test('builds one independent bundle per widget into dist/widgets/<kind>', () => {
    const config = createWidgetViteConfig(join(repositoryRoot, 'src', 'widgets', 'follow'), 'follow');
    expect(config.root).toBe(join(repositoryRoot, 'src', 'widgets', 'follow'));
    expect(config.base).toBe('./');
    expect(config.build).toEqual({
      // Vue stays external so host and templates share the single
      // importmap-resolved instance (one reactivity system per page).
      rollupOptions: { external: ['vue'] },
      outDir: join(repositoryRoot, 'dist', 'widgets', 'follow'),
      emptyOutDir: true,
      sourcemap: false,
    });
    expect(config.plugins).toHaveLength(2);
    expect(config.plugins?.[1]).toMatchObject({ name: 'tiktools-widget-runtime-assets' });
  });

  test('each call creates its own Vue plugin instance', () => {
    const a = createWidgetViteConfig('/r/src/widgets/a', 'a');
    const b = createWidgetViteConfig('/r/src/widgets/b', 'b');
    expect(a.plugins?.[0]).not.toBe(b.plugins?.[0]);
  });

  test('rejects a kind that is unsafe or does not match the widget directory', () => {
    expect(() => createWidgetViteConfig('/r/src/widgets/follow', '../follow')).toThrow(/invalid widget kind/);
    expect(() => createWidgetViteConfig('/r/src/widgets/follow', '')).toThrow(/invalid widget kind/);
    expect(() => createWidgetViteConfig('/r/src/widgets/gift', 'follow')).toThrow(/does not match/);
  });

  test('the unified overlay config delegates to it and every gateway kind stays a valid widget kind', async () => {
    const { default: config } = await import('../../../src/widgets/overlay/vite.config.ts');
    expect(config.root).toBe(join(repositoryRoot, 'src', 'widgets', 'overlay'));
    expect(config.build?.outDir).toBe(join(repositoryRoot, 'dist', 'widgets', 'overlay'));
    // `bun scripts/task.ts widgets` builds the overlay bundle once and copies it
    // into every gateway kind directory, so each kind must remain a valid kind.
    for (const kind of GATEWAY_WIDGET_KINDS) {
      const kindConfig = createWidgetViteConfig(join(repositoryRoot, 'src', 'widgets', kind), kind);
      expect(kindConfig.build?.outDir).toBe(join(repositoryRoot, 'dist', 'widgets', kind));
    }
  });
});
