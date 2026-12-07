import { isAbsolute, join, resolve } from 'node:path';
import { isFile as artifactIsFile, replaceDirectory } from './lib/fs-artifacts.ts';

/**
 * Replace the `web/` directory a packaged desktop host reads with a fresh
 * copy of `dist/web`. The release host never falls back to `dist/web`: it
 * loads `<executable directory>/web/index.html` (see
 * `FrontendSource::from_environment` in tiktools-desktop). Without this step
 * a rebuilt binary can keep serving an older bundle, including CSS whose
 * Vue scope ids no longer match the JS that ships with it.
 *
 * Usage: bun scripts/sync-web-assets.ts [target-web-directory] [source-web-directory]
 * Default target: target/release/web (beside the release binary).
 * Default source: dist/web.
 */
const repositoryRoot = resolve(import.meta.dir, '..');
const sourceArgument = process.argv[3]?.trim();
const source = sourceArgument
  ? (isAbsolute(sourceArgument) ? resolve(sourceArgument) : resolve(repositoryRoot, sourceArgument))
  : resolve(repositoryRoot, 'dist', 'web');
const requested = process.argv[2]?.trim();
const target = requested
  ? (isAbsolute(requested) ? resolve(requested) : resolve(repositoryRoot, requested))
  : resolve(repositoryRoot, 'target', 'release', 'web');

function fail(message: string): never {
  throw new Error(`sync-web-assets failed: ${message}`);
}

if (!(await artifactIsFile(join(source, 'index.html')))) {
  fail(`${source}/index.html is missing; run \`bun scripts/task.ts frontend-build\` first`);
}

await replaceDirectory(source, target);

console.log(`Synced ${source} -> ${target}`);
