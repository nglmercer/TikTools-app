import { readFile, stat } from 'node:fs/promises';
import { join } from 'node:path';
import { externalPluginDirectories } from './external-plugins.ts';

export type DevelopmentPluginSource = {
  packageDirectory: string;
  cargoTargetDirectory: string;
  origin: 'first-party' | 'external';
};

/** Cargo build profile used when staging a process plugin into `.dev-plugins`. */
export type DevelopmentPluginBuildProfile = 'debug' | 'release';

/**
 * Performance-sensitive process plugins staged as release builds by default.
 *
 * Development staging otherwise builds every process plugin in the debug
 * profile, whose unoptimized code cannot meet these plugins' manifest
 * timeouts (textintel runs a 250ms evidence budget per chat event;
 * moderation runs neural inference on every comment): a debug textintel
 * binary is ~16x the release size and its per-event cost blows the budget
 * on live input, surfacing as spurious processor timeouts. Ordinary
 * plugins stay debug so their rebuilds remain fast.
 */
export const RELEASE_DEVELOPMENT_PLUGIN_IDS: readonly string[] = ['moderation', 'textintel'];

/** Environment variable that replaces {@link RELEASE_DEVELOPMENT_PLUGIN_IDS} wholesale. */
export const RELEASE_DEVELOPMENT_PLUGINS_ENV = 'TIKTOOLS_DEV_PLUGINS_RELEASE';

/**
 * Resolves the staging profile for one plugin id. When
 * `TIKTOOLS_DEV_PLUGINS_RELEASE` is set — even to an empty value — it is a
 * comma-separated id list that replaces the default release set exactly
 * (empty means every plugin stages debug, e.g. for fast local iteration on
 * textintel itself). When it is unset, the default set applies.
 */
export function developmentPluginBuildProfile(
  pluginId: string,
  environment: NodeJS.ProcessEnv = process.env,
): DevelopmentPluginBuildProfile {
  const override = environment[RELEASE_DEVELOPMENT_PLUGINS_ENV];
  const releaseIds = override === undefined
    ? RELEASE_DEVELOPMENT_PLUGIN_IDS
    : override.split(',').map((entry) => entry.trim()).filter(Boolean);
  return releaseIds.includes(pluginId) ? 'release' : 'debug';
}

async function isFile(path: string): Promise<boolean> {
  return stat(path).then((entry) => entry.isFile(), () => false);
}

async function manifestId(packageDirectory: string): Promise<string | null> {
  try {
    const manifest = JSON.parse(await readFile(join(packageDirectory, 'plugin.json'), 'utf8')) as { id?: unknown };
    return typeof manifest.id === 'string' && manifest.id.length > 0 ? manifest.id : null;
  } catch {
    return null;
  }
}

/** First-party reference plugins that are not duplicated in the external examples checkout. */
export function firstPartyPluginDirectories(repositoryRoot: string): string[] {
  return [join(repositoryRoot, 'examples', 'plugin-twitch')];
}

/** Development package sources, first-party first so the canonical reference in this checkout wins an id conflict. */
export async function developmentPluginSources(
  repositoryRoot: string,
  pluginsRepository: string | null,
): Promise<DevelopmentPluginSource[]> {
  const sources: DevelopmentPluginSource[] = [];
  const seen = new Set<string>();
  for (const packageDirectory of firstPartyPluginDirectories(repositoryRoot)) {
    if (!await isFile(join(packageDirectory, 'plugin.json'))) continue;
    const id = await manifestId(packageDirectory);
    if (id) seen.add(id);
    sources.push({ packageDirectory, cargoTargetDirectory: join(repositoryRoot, 'target'), origin: 'first-party' });
  }
  if (!pluginsRepository) return sources;
  for (const packageDirectory of await externalPluginDirectories(pluginsRepository)) {
    const id = await manifestId(packageDirectory);
    if (id && seen.has(id)) {
      console.log(`Skipping ${id} from the external checkout: the first-party reference plugin is authoritative in development.`);
      continue;
    }
    if (id) seen.add(id);
    sources.push({ packageDirectory, cargoTargetDirectory: join(pluginsRepository, 'target'), origin: 'external' });
  }
  return sources;
}
