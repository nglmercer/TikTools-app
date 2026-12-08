import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { existsSync } from 'node:fs';
import { dirname, join, resolve, sep } from 'node:path';
import {
  APP_RECIPE_MODULES,
  GUIDED_HELP_RECIPE_MODULES,
  PLUGIN_RECIPE_MODULES,
  UTILITY_CSS_NON_MODULE_STYLESHEETS,
} from './lib/utility-css-bundles.ts';

const root = resolve(import.meta.dir, '..');
const checkMode = process.argv.includes('--check');
const targetDir = process.env.CARGO_TARGET_DIR ?? 'target';
const executable = process.platform === 'win32' ? 'tiktools-utilitycss.exe' : 'tiktools-utilitycss';
const cargoBinary = join(resolve(root, targetDir), 'debug', executable);
const cachedBinary = join(root, '.cache/utilitycss', executable);
const cacheBinary = process.env.TIKTOOLS_UTILITYCSS_CACHE_BINARY === '1';
const binary = cacheBinary && existsSync(cachedBinary) ? cachedBinary : cargoBinary;

const pluginTypescript = join(root, 'packages/plugin-ui/src/utility.generated.ts');
const widgetStylesheet = join(root, 'src/widgets/sdk/utility.generated.css');
const hostPluginStylesheet = join(root, 'src/web/app/styles/plugin.generated.css');
const guidedHelpStylesheet = join(root, 'src/web/app/styles/guided-help.generated.css');
const appStylesheet = join(root, 'src/web/app/styles/app.generated.css');
const appGlobalStylesheet = join(root, 'src/web/app/styles/app-global.generated.css');
const demoStylesheet = join(root, 'src/web/app/styles/demo.generated.css');

/** Scan roots whose candidates feed the host plugin-management bundle. */
const PLUGIN_SCAN_ROOTS = [
  'src/web/pages/plugin-page',
  'src/web/pages/plugins',
  'src/web/widgets/plugin-page',
  'src/web/widgets/plugin-details',
  'src/web/features/configure-plugin-settings',
  'src/web/features/configure-plugin-connection',
  'src/web/features/manage-plugin-update-policy',
  'src/web/features/install-plugin',
  'src/web/widgets/plugin-catalog',
  'src/web/widgets/plugin-remote-details',
  'src/web/widgets/plugin-preferences',
  'src/web/widgets/plugin-jobs',
  'src/web/widgets/plugin-progress',
  'src/web/widgets/plugin-servers',
  'src/web/widgets/plugin-processors',
];

/** Scan roots whose candidates feed the main app bundle. */
const APP_SCAN_ROOTS = [
  'src/web/shared/ui',
  'src/web/entities',
  'src/web/widgets',
  'src/web/shared/diagnostics',
  'src/web/features',
  'src/web/pages',
  'src/web/demo',
];

const GUIDED_HELP_SCAN_ROOTS = ['src/web/features/guided-help'];

function run(command: string, args: string[]): void {
  const result = spawnSync(command, args, { cwd: root, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed with exit code ${result.status ?? 'unknown'}`);
}

async function compile(
  output: string,
  inputs: string[],
  stylesheet?: string,
  postStylesheets: string[] = [],
  excludes: string[] = [],
): Promise<string> {
  const stylesheetArgs = stylesheet ? ['--stylesheet', stylesheet] : [];
  const postArgs = postStylesheets.flatMap((path) => ['--post-stylesheet', path]);
  const excludeArgs = excludes.flatMap((path) => ['--exclude', path]);
  run(binary, ['--output', output, ...stylesheetArgs, ...postArgs, ...excludeArgs, ...inputs]);
  return readFile(output, 'utf8');
}

/**
 * Concatenates a bundle's ordered recipe modules into one stylesheet for the
 * compiler. Assembly is host-side: the upstream transformer composes
 * `@reference` files without emitting them and never evaluates `@import`, so
 * the only way for every module's rules to be emitted exactly once, in
 * manifest (cascade) order, is to hand the compiler the joined stylesheet.
 * Same-file `@apply` custom-class composition keeps working because the
 * joined file preserves definition order.
 */
async function assembleModules(modules: readonly string[], output: string): Promise<string> {
  if (new Set(modules).size !== modules.length) {
    throw new Error('duplicate entries in a utility-css recipe manifest (scripts/lib/utility-css-bundles.ts)');
  }
  const parts: string[] = [];
  for (const modulePath of modules) {
    const content = await readFile(join(root, modulePath), 'utf8').catch((cause: unknown) => {
      throw new Error(`recipe module ${modulePath} cannot be read: ${cause instanceof Error ? cause.message : String(cause)}`);
    });
    parts.push(content.endsWith('\n') ? content : `${content}\n`);
  }
  await writeFile(output, parts.join(''));
  return output;
}

async function collectCssFiles(relativeDir: string, found: string[]): Promise<void> {
  const entries = await readdir(join(root, relativeDir), { withFileTypes: true });
  entries.sort((a, b) => a.name.localeCompare(b.name));
  for (const entry of entries) {
    const child = `${relativeDir}/${entry.name}`;
    if (entry.isDirectory()) {
      await collectCssFiles(child, found);
    } else if (entry.isFile() && entry.name.endsWith('.css') && !entry.name.endsWith('.generated.css')) {
      found.push(child.split(sep).join('/'));
    }
  }
}

/**
 * Fails when a stylesheet under a bundle's module roots is not registered in
 * the manifest, so a new component's styles can never silently ship unstyled
 * (runtime code may only import generated artifacts, never module files).
 */
async function assertModulesRegistered(
  bundle: string,
  registered: ReadonlySet<string>,
  moduleRoots: readonly string[],
): Promise<void> {
  const found: string[] = [];
  for (const moduleRoot of moduleRoots) {
    if ((await stat(join(root, moduleRoot))).isDirectory()) await collectCssFiles(moduleRoot, found);
  }
  const missing = found.filter((path) => !registered.has(path)).sort();
  if (missing.length > 0) {
    throw new Error(
      `${bundle} bundle: unregistered recipe module(s):\n${missing.map((path) => `  ${path}`).join('\n')}\n` +
      'register each file in scripts/lib/utility-css-bundles.ts in cascade order',
    );
  }
}

function pluginSource(css: string): string {
  return `/** Generated by scripts/generate-utility-css.ts; do not edit. */\nexport const PLUGIN_UI_UTILITY_CSS = ${JSON.stringify(css)};\n`;
}

function widgetSource(css: string): string {
  return `/* Generated by scripts/generate-utility-css.ts; do not edit. */\n${css}`;
}

function hostPluginSource(css: string): string {
  return `/* Generated by scripts/generate-utility-css.ts; do not edit. */\n${css}`;
}

function comparableGeneratedText(content: string): string {
  return content.replaceAll('\r\n', '\n');
}

async function writeChecked(path: string, content: string): Promise<void> {
  // authored recipes may carry CRLF through composition; the artifact is always LF
  content = comparableGeneratedText(content);
  if (checkMode) {
    const current = await readFile(path, 'utf8').catch(() => '');
    if (comparableGeneratedText(current) !== content) {
      throw new Error(`${path} is stale or missing; run \`bun scripts/generate-utility-css.ts\``);
    }
    return;
  }
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, content);
}

async function main(): Promise<void> {
  if (binary !== cachedBinary) {
    run(process.execPath, ['scripts/cargo-with-linker.mjs', 'build', '-p', 'tiktools-utilitycss', '--locked']);
    if (cacheBinary) {
      await mkdir(dirname(cachedBinary), { recursive: true });
      await copyFile(cargoBinary, cachedBinary);
    }
  }
  // Module roots overlap across bundles (plugin surfaces live under the app
  // scan roots), so registration is checked against every bundle's manifest.
  const registeredModules = new Set<string>([
    ...APP_RECIPE_MODULES,
    ...PLUGIN_RECIPE_MODULES,
    ...GUIDED_HELP_RECIPE_MODULES,
    ...UTILITY_CSS_NON_MODULE_STYLESHEETS,
  ]);
  await assertModulesRegistered('app', registeredModules, [...APP_SCAN_ROOTS, 'src/web/app/layout']);
  await assertModulesRegistered('plugin', registeredModules, PLUGIN_SCAN_ROOTS);
  await assertModulesRegistered('guided-help', registeredModules, GUIDED_HELP_SCAN_ROOTS);
  const temporary = await mkdtemp(join(tmpdir(), 'tiktools-utilitycss-'));
  try {
    const pluginCss = await compile(join(temporary, 'plugin-ui.css'), ['packages/plugin-ui/src'], 'packages/plugin-ui/src/recipes.css');
    const widgetCss = await compile(join(temporary, 'widgets.css'), ['src/widgets'], 'src/widgets/recipes.css');
    const hostPluginCss = await compile(
      join(temporary, 'host-plugin.css'),
      PLUGIN_SCAN_ROOTS,
      await assembleModules(PLUGIN_RECIPE_MODULES, join(temporary, 'plugin-bundle.css')),
    );
    await writeChecked(pluginTypescript, pluginSource(pluginCss));
    await writeChecked(widgetStylesheet, widgetSource(widgetCss));
    const guidedHelpCss = await compile(
      join(temporary, 'guided-help.css'),
      ['src/web/features/guided-help', 'packages/plugin-ui/src/tour.ts'],
      await assembleModules(GUIDED_HELP_RECIPE_MODULES, join(temporary, 'guided-help-bundle.css')),
    );
    const appCss = await compile(
      join(temporary, 'app.css'),
      APP_SCAN_ROOTS,
      await assembleModules(APP_RECIPE_MODULES, join(temporary, 'app-bundle.css')),
      [],
      // Plugin-management and guided-help surfaces ship in their own bundles;
      // excluding their roots keeps the app scan disjoint instead of
      // generating the same utility rules into two bundles.
      [...PLUGIN_SCAN_ROOTS, ...GUIDED_HELP_SCAN_ROOTS],
    );
    const appGlobalCss = await compile(
      join(temporary, 'app-global.css'),
      ['src/web/app/main.ts'],
      'src/web/app/styles/tokens.css',
      [
        'src/web/app/styles/base.css',
        'src/web/app/styles/local-browser.css',
        'src/web/app/styles/responsive.css',
        'src/web/app/styles/motion.css',
      ],
    );
    const demoCss = await compile(
      join(temporary, 'demo.css'),
      ['src/web/demo/main.ts'],
      'src/web/demo/demo.css',
      ['src/web/demo/showcase/showcase.css'],
    );
    await writeChecked(hostPluginStylesheet, hostPluginSource(hostPluginCss));
    await writeChecked(guidedHelpStylesheet, hostPluginSource(guidedHelpCss));
    await writeChecked(appStylesheet, hostPluginSource(appCss));
    await writeChecked(appGlobalStylesheet, hostPluginSource(appGlobalCss));
    await writeChecked(demoStylesheet, hostPluginSource(demoCss));
    if (checkMode) console.log('utilitycss generated artifacts are up to date');
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

await main();
