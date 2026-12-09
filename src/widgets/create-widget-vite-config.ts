import vue from '@vitejs/plugin-vue';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { basename, dirname, join, resolve } from 'node:path';
import { defineConfig, type Plugin, type UserConfig } from 'vite';

const WIDGET_KIND = /^[a-z][a-z0-9-]*$/;

/**
 * Emits the vendored Vue runtime as `vue.js` next to the bundle. Compiled
 * widget templates (built by the host's vize pipeline) import bare `vue`;
 * the page importmap resolves that specifier to this asset. The importmap
 * stays inline in `index.html`: browsers do not fetch external ones, and
 * the gateway allowlists this exact inline script by SHA-256 in its CSP.
 */
function vueRuntimeAsset(): Plugin {
  return {
    name: 'tiktools-vue-runtime-asset',
    generateBundle() {
      const vueEntry = createRequire(import.meta.url).resolve('vue');
      const source = readFileSync(join(dirname(vueEntry), 'dist/vue.runtime.esm-browser.prod.js'));
      this.emitFile({ type: 'asset', fileName: 'vue.js', source });
    },
  };
}

/**
 * Vite configuration shared by the standalone OBS widgets under
 * `src/widgets/<kind>/`. Each widget builds its own `index.html` entry into
 * `dist/widgets/<kind>/` as an independent bundle the event gateway serves at
 * `/widgets/<kind>/`; the relative `base` keeps assets resolving under that
 * prefix. Only that widget's output directory is emptied.
 *
 * Loaded by Vite in Node (`vite build --config src/widgets/<kind>/vite.config.ts`),
 * so it must not import anything from Bun. Run all widget builds with
 * `bun scripts/task.ts widgets`.
 *
 * @param widgetRoot Directory of the widget (`import.meta.dirname` of its config).
 * @param kind Widget kind; it must match the widget directory name.
 */
export function createWidgetViteConfig(widgetRoot: string, kind: string): UserConfig {
  if (!WIDGET_KIND.test(kind)) throw new Error(`invalid widget kind: ${JSON.stringify(kind)}`);
  if (basename(widgetRoot) !== kind) {
    throw new Error(`widget kind "${kind}" does not match its directory ${widgetRoot}`);
  }
  return defineConfig({
    root: widgetRoot,
    base: './',
    plugins: [vue(), vueRuntimeAsset()],
    build: {
      outDir: resolve(widgetRoot, '..', '..', '..', 'dist', 'widgets', kind),
      emptyOutDir: true,
      sourcemap: false,
    },
  });
}
