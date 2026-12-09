import vue from '@vitejs/plugin-vue';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { basename, dirname, join, resolve } from 'node:path';
import { defineConfig, type Plugin, type UserConfig } from 'vite';

const WIDGET_KIND = /^[a-z][a-z0-9-]*$/;

/**
 * Emits the vendored runtimes next to the bundle: `vue.js`, `three.js`
 * and the gsap entry trio (`gsap.js` + its relative siblings). Compiled
 * widget templates (built by the host's vize pipeline) import bare
 * `vue`/`three`/`gsap`; the page importmap resolves those specifiers to
 * these assets, so scripted templates never fetch third-party code.
 * The importmap stays inline in `index.html`: browsers do not fetch
 * external ones, and the gateway allowlists this exact inline script
 * by SHA-256 in its CSP.
 */
function widgetRuntimeAssets(): Plugin {
  return {
    name: 'tiktools-widget-runtime-assets',
    generateBundle() {
      const requireEntry = createRequire(import.meta.url);
      const vueEntry = requireEntry.resolve('vue');
      const vueSource = readFileSync(join(dirname(vueEntry), 'dist/vue.runtime.esm-browser.prod.js'));
      this.emitFile({ type: 'asset', fileName: 'vue.js', source: vueSource });
      // three's exports map hides ./package.json; its entry resolves
      // into build/, so the package root is one level up.
      const threeDir = join(dirname(requireEntry.resolve('three')), '..');
      this.emitFile({
        type: 'asset',
        fileName: 'three.js',
        source: readFileSync(join(threeDir, 'build/three.module.js')),
      });
      // three.module.js re-exports from three.core.js (relative import).
      this.emitFile({
        type: 'asset',
        fileName: 'three.core.js',
        source: readFileSync(join(threeDir, 'build/three.core.js')),
      });
      const gsapDir = dirname(requireEntry.resolve('gsap/package.json'));
      for (const file of ['index.js', 'gsap-core.js', 'CSSPlugin.js']) {
        this.emitFile({
          type: 'asset',
          fileName: file === 'index.js' ? 'gsap.js' : file,
          source: readFileSync(join(gsapDir, file)),
        });
      }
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
    plugins: [vue(), widgetRuntimeAssets()],
    build: {
      rollupOptions: {
        // Template and runtime code must share ONE Vue instance: the
        // importmap-resolved vue.js. Bundling a second copy into the
        // entry chunk would split reactivity (refs from compiled
        // templates would not trigger renders in the host app).
        external: ['vue'],
      },
      outDir: resolve(widgetRoot, '..', '..', '..', 'dist', 'widgets', kind),
      emptyOutDir: true,
      sourcemap: false,
    },
  });
}
