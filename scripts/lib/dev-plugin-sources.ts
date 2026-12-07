import { readFile, stat } from 'node:fs/promises';
import { join } from 'node:path';
import { externalPluginDirectories } from './external-plugins.ts';

export type DevelopmentPluginSource = {
  packageDirectory: string;
  cargoTargetDirectory: string;
  origin: 'first-party' | 'external';
};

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
