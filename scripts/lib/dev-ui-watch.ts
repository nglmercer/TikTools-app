/**
 * Dev-loop UI watching: rebuilds a plugin's webview UI when its source
 * changes, re-stages the dist output, and notifies the running host through
 * `plugins.ui-changed` so open frames reload without restarting anything.
 *
 * Design constraints honored here:
 * - Rebuilds are strictly serialized (2-CPU dev machines) and debounced per
 *   plugin; a burst of saves collapses into one build.
 * - The watcher never throws: a broken build is logged and the loop lives
 *   on, because the dev server must survive broken intermediate states.
 * - Editing the vendored `@tiktools/plugin-ui` kit rebuilds every webview
 *   UI, since any of them may consume it.
 */
import { copyFile, cp, mkdir, readFile, rm, stat } from 'node:fs/promises';
import { basename, dirname, join } from 'node:path';
import { watch, type FSWatcher } from 'chokidar';
import { buildPluginUi } from './plugin-build.ts';
import { developmentPluginSources } from './dev-plugin-sources.ts';
import { compilePluginArtifacts } from './devkit.ts';
import { callDevControl } from './dev-control.ts';

const DEBOUNCE_MS = 400;
const KIT_PREFIX = 'vendor/tiktools-plugin-ui';

type ManifestShape = {
  id?: unknown;
  runtime?: unknown;
  pages?: unknown;
  [key: string]: unknown;
};

async function exists(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

function run(command: string, args: string[], cwd: string): void {
  // cwd comes from buildPluginUi: the plugins repository root, where vite
  // resolves the checkout's own node_modules.
  const result = Bun.spawnSync({ cmd: [command, ...args], cwd, stdout: 'inherit', stderr: 'inherit' });
  if (!result.success) throw new Error(`${command} ${args.join(' ')} exited with code ${result.exitCode}`);
}

type WatchedPlugin = {
  id: string;
  packageDirectory: string;
  uiSourceDirectory: string;
  stagedDirectory: string;
};

/** A package participates when its manifest declares a webview `ui.entry` —
 * the exact signal `buildPluginUi` keys on — regardless of runtime. */
async function webviewUiPlugins(
  repositoryRoot: string,
  pluginsRepository: string | null,
  developmentPluginRoot: string,
): Promise<WatchedPlugin[]> {
  const found: WatchedPlugin[] = [];
  for (const source of await developmentPluginSources(repositoryRoot, pluginsRepository)) {
    const packageDirectory = source.packageDirectory;
    const manifestPath = join(packageDirectory, 'plugin.json');
    const uiSourceDirectory = join(packageDirectory, 'ui');
    if (!await exists(manifestPath)) continue;
    try {
      const manifest = JSON.parse(await readFile(manifestPath, 'utf8')) as ManifestShape;
      const ui = manifest.ui as { entry?: unknown } | undefined;
      if (typeof ui?.entry !== 'string') continue;
      if (!await exists(join(uiSourceDirectory, 'index.html'))) continue;
      if (typeof manifest.id !== 'string' || manifest.id.length === 0) continue;
      found.push({
        id: manifest.id,
        packageDirectory,
        uiSourceDirectory,
        stagedDirectory: join(developmentPluginRoot, manifest.id),
      });
    } catch {
      // A malformed manifest fails the staging build already; watching skips it quietly.
    }
  }
  return found;
}

/** Rebuilds one plugin UI and re-stages the output — the UI-only slice of
 * `stagePlugin`, so no cargo build ever runs on the watch path. */
async function rebuildAndRestageUi(repositoryRoot: string, plugin: WatchedPlugin): Promise<boolean> {
  const manifestPath = join(plugin.packageDirectory, 'plugin.json');
  const manifest = JSON.parse(await readFile(manifestPath, 'utf8')) as ManifestShape;
  const ui = await buildPluginUi({
    directory: plugin.packageDirectory,
    manifestPath,
    manifest,
    exec: (command, args, cwd) => run(command, args, cwd),
  });
  if (!ui) return false;
  const target = join(plugin.stagedDirectory, dirname(ui.entry));
  await rm(target, { recursive: true, force: true });
  await mkdir(dirname(target), { recursive: true });
  await cp(ui.source, target, { recursive: true });
  const recipes = join(plugin.packageDirectory, 'recipes.css');
  if (await exists(recipes)) await copyFile(recipes, join(plugin.stagedDirectory, 'recipes.css'));
  // No-build Vue sources are only half of the runtime contract: regenerate
  // their `.devcache` modules/styles before notifying open frames.
  await compilePluginArtifacts(repositoryRoot, plugin.packageDirectory, plugin.stagedDirectory);
  return true;
}

export interface DevUiWatchHandle {
  close(): Promise<void>;
}

/**
 * Starts watching the external plugins checkout for UI source changes.
 * Returns null when there is nothing to watch; never throws.
 */
export async function startDevUiWatch(
  repositoryRoot: string,
  pluginsRepository: string | null,
  developmentPluginRoot: string,
): Promise<DevUiWatchHandle | null> {
  const plugins = await webviewUiPlugins(repositoryRoot, pluginsRepository, developmentPluginRoot);
  if (plugins.length === 0) return null;

  // Serial rebuild queue: at most one vite build at a time, trailing-edge
  // debounce per plugin, kit edits fan out to every plugin.
  let queue: Promise<void> = Promise.resolve();
  const pending = new Map<string, ReturnType<typeof setTimeout>>();
  const enqueue = (plugin: WatchedPlugin): void => {
    const existing = pending.get(plugin.id);
    if (existing) clearTimeout(existing);
    pending.set(plugin.id, setTimeout(() => {
      pending.delete(plugin.id);
      queue = queue.then(async () => {
        try {
          if (!await rebuildAndRestageUi(repositoryRoot, plugin)) return;
          await callDevControl('plugins.ui-changed', { pluginId: plugin.id });
          console.log(`[ui-watch] ${plugin.id}: rebuilt, staged, frame reload notified.`);
        } catch (error) {
          console.warn(`[ui-watch] ${plugin.id}: ${error instanceof Error ? error.message : String(error)}`);
        }
      });
    }, DEBOUNCE_MS));
  };

  const watchers: FSWatcher[] = [];
  for (const plugin of plugins) {
    const watcher = watch(plugin.uiSourceDirectory, {
      ignoreInitial: true,
      ignored: [/(^|[/\\])dist([/\\]|$)/, /(^|[/\\])node_modules([/\\]|$)/],
      depth: 8,
    });
    watcher.on('all', () => enqueue(plugin));
    watchers.push(watcher);
    const recipesWatcher = watch(join(plugin.packageDirectory, 'recipes.css'), { ignoreInitial: true });
    recipesWatcher.on('all', () => enqueue(plugin));
    watchers.push(recipesWatcher);
  }

  // The vendored kit is shared input for every webview UI.
  const kitDirectory = pluginsRepository ? join(pluginsRepository, KIT_PREFIX, 'src') : null;
  if (kitDirectory && await exists(kitDirectory)) {
    const kitWatcher = watch(kitDirectory, { ignoreInitial: true, depth: 4 });
    kitWatcher.on('all', () => {
      for (const plugin of plugins) enqueue(plugin);
    });
    watchers.push(kitWatcher);
  }

  console.log(`[ui-watch] watching ${plugins.length} plugin UI${plugins.length === 1 ? '' : 's'} for changes.`);
  return {
    async close() {
      for (const timeout of pending.values()) clearTimeout(timeout);
      await Promise.all(watchers.map((watcher) => watcher.close()));
    },
  };
}

export function pluginsRootOf(pluginsRepository: string): string {
  return join(pluginsRepository, 'plugins');
}

/** Directory name of a plugin inside the checkout, for diagnostics. */
export function pluginDirName(plugin: WatchedPlugin): string {
  return basename(plugin.packageDirectory);
}
