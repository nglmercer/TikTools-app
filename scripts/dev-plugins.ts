import { chmod, copyFile, cp, mkdir, readFile, rm, stat, writeFile } from 'node:fs/promises';
import { basename, dirname, join, resolve } from 'node:path';
import { PLUGINS_REPO_ENV, PLUGINS_REPO_NAME, resolvePluginsRepository } from './lib/external-plugins.ts';
import {
  developmentPluginBuildProfile,
  developmentPluginSources,
  type DevelopmentPluginBuildProfile,
  type DevelopmentPluginSource,
} from './lib/dev-plugin-sources.ts';
import { compilePluginArtifacts } from './lib/devkit.ts';
import { compileNapiVmGuest, prepareNativeAddons, siblingSourceDirectory } from './lib/napi-vm.ts';
import { readExamplePluginManifest, requiredManifestString, type ExamplePluginManifest } from './lib/plugin-manifest.ts';
import { GATEWAY_PLUGIN_ID, stageGatewayWidgets } from './lib/gateway-widgets.ts';
import { detectHostTarget } from './lib/plugin-targets.ts';
import { buildPluginUi, executableName, pluginCargoManifest, processBinaryName } from './lib/plugin-build.ts';

export const repositoryRoot = resolve(import.meta.dir, '..');
const cargoWrapper = join(repositoryRoot, 'scripts', 'cargo-with-linker.mjs');
// Staging builds up to ten plugins in one run; suppress the wrapper's
// "using kache/mold" notice after the first invocation so startup logs stay
// focused on what actually changed. Errors and warnings are unaffected.
const quietCargoEnvironment = { TIKTOOLS_CARGO_WRAPPER_QUIET: '1' };
const developmentPluginRoot = join(repositoryRoot, '.dev-plugins');
type PluginManifest = ExamplePluginManifest;


function run(command: string, args: string[], cwd = repositoryRoot, environment: Record<string, string> = {}): void {
  const result = Bun.spawnSync({
    cmd: [command, ...args],
    cwd,
    env: { ...process.env, ...environment },
    stdout: 'inherit',
    stderr: 'inherit',
  });
  if (!result.success) {
    throw new Error(`${command} ${args.join(' ')} exited with code ${result.exitCode}`);
  }
}

async function exists(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

async function copyContent(source: string, target: string, directories: readonly string[]): Promise<void> {
  for (const directory of directories) {
    const sourceDirectory = join(source, directory);
    if (await exists(sourceDirectory)) {
      await cp(sourceDirectory, join(target, directory), { recursive: true });
    }
  }
}

/** Host executable suffix, resolved through the shared target helper so dev and release naming agree. */
function stagedEntryName(entry: string): string {
  return detectHostTarget().os === 'windows' && !entry.toLowerCase().endsWith('.exe') ? `${entry}.exe` : entry;
}

/** ort-sys 2.0-rc.13's copy-dylibs build script assumes these profile
 * subdirectories exist. Current Cargo nests build-script output one level
 * deeper than the script expects, so a clean target makes symlink creation
 * fail before the plugin itself compiles. Creating the two directories is
 * harmless for every other crate and keeps local development unblocked; the
 * proper fix belongs upstream in ort-sys. */
async function prepareOrtCopyDylibsDirectories(
  targetDirectory: string,
  profile: DevelopmentPluginBuildProfile,
): Promise<void> {
  for (const directory of ['examples', 'deps']) {
    await mkdir(join(targetDirectory, profile, 'build', directory), { recursive: true });
  }
}

/**
 * Stage one package from the external plugin repository into
 * `.dev-plugins/<id>`. Layouts:
 *
 * - `declarative`: the manifest (plus assets/dist/locales) only.
 * - `process` with `Cargo.toml`: a cargo package built in place.
 * - `process` with `backend/Cargo.toml` (+ optional `ui/`): the backend
 *   binary at the manifest entry plus the built plugin UI.
 * - `napi-vm`: the compiled TypeScript guest plus staged native addons.
 */
async function stagePlugin(source: DevelopmentPluginSource): Promise<boolean> {
  const packageDirectory = source.packageDirectory;
  const manifestPath = join(packageDirectory, 'plugin.json');
  const { manifest, id, runtime } = await readExamplePluginManifest(manifestPath);
  const stagedDirectory = join(developmentPluginRoot, id);
  if (runtime === 'napi-vm') {
    return await stageNapiVm(packageDirectory, manifestPath, manifest, id, stagedDirectory);
  }
  if (runtime !== 'declarative' && runtime !== 'process') {
    console.log(`Skipping ${id}: development staging does not build ${runtime} packages.`);
    return false;
  }

  let builtEntryPath: string | null = null;
  let entry: string | null = null;
  let targetDirectory: string | null = null;
  let buildProfile: DevelopmentPluginBuildProfile = 'debug';
  let stagedManifest: PluginManifest = { ...manifest };
  if (runtime === 'process') {
    const cargoManifestPath = await pluginCargoManifest(packageDirectory);
    if (!cargoManifestPath) {
      throw new Error(`${manifestPath} is a process plugin without Cargo.toml or backend/Cargo.toml`);
    }
    const binaryName = await processBinaryName(cargoManifestPath, requiredManifestString(manifest.entry, 'entry', manifestPath));
    targetDirectory = source.cargoTargetDirectory;
    // Performance-sensitive plugins (see RELEASE_DEVELOPMENT_PLUGIN_IDS)
    // stage optimized builds so their manifest timeouts reflect the shipped
    // release cost, not debug glue; ordinary plugins stay debug.
    buildProfile = developmentPluginBuildProfile(id);
    console.log(`Building development plugin ${id} (${buildProfile})...`);
    await prepareOrtCopyDylibsDirectories(targetDirectory, buildProfile);
    run('node', [cargoWrapper, 'build', '--locked', ...(buildProfile === 'release' ? ['--release'] : []), '--bin', binaryName, '--manifest-path', cargoManifestPath, '--target-dir', targetDirectory], repositoryRoot, quietCargoEnvironment);
    builtEntryPath = join(targetDirectory, buildProfile, executableName(binaryName, detectHostTarget().os === 'windows'));
    if (!(await exists(builtEntryPath))) {
      throw new Error(`Cargo built ${id}, but its binary was not found at ${builtEntryPath}`);
    }
    entry = stagedEntryName(requiredManifestString(manifest.entry, 'entry', manifestPath).replaceAll('\\', '/'));
    stagedManifest = { ...manifest, entry };
  }

  try {
    // Copy the small development package directly. `dev stage` is correct but
    // pays a full archive/extract pass for binaries that can exceed 300 MiB;
    // doing that for every process plugin made routine startup take minutes.
    await rm(stagedDirectory, { recursive: true, force: true });
    await mkdir(stagedDirectory, { recursive: true });
    if (runtime === 'process' && builtEntryPath && entry && targetDirectory) {
      const stagedEntryPath = join(stagedDirectory, entry);
      await mkdir(dirname(stagedEntryPath), { recursive: true });
      await copyFile(builtEntryPath, stagedEntryPath);
      // Rust plugins linking the ORT WebGPU EP need libwebgpu_dawn next to the
      // binary: ort ships it as a NEEDED dependency resolved through $ORIGIN.
      // The library must come from the same profile that produced the binary.
      for (const runtimeLibrary of ['libwebgpu_dawn.so', 'webgpu_dawn.dll', 'libwebgpu_dawn.dylib']) {
        for (const runtimeLibraryPath of [
          join(targetDirectory, buildProfile, runtimeLibrary),
          join(targetDirectory, buildProfile, 'build', runtimeLibrary),
        ]) {
          if (await exists(runtimeLibraryPath)) {
            // copyFile dereferences the cache symlink: a staged development plugin must keep
            // working if the shared ort cache is cleaned or moved.
            await copyFile(runtimeLibraryPath, join(dirname(stagedEntryPath), runtimeLibrary));
            break;
          }
        }
      }
      if (detectHostTarget().os !== 'windows') await chmod(stagedEntryPath, 0o755);
    }
    await copyContent(packageDirectory, stagedDirectory, ['assets', 'dist', 'locales']);
    const recipes = join(packageDirectory, 'recipes.css');
    if (await exists(recipes)) await copyFile(recipes, join(stagedDirectory, 'recipes.css'));
    await stagePluginUi(packageDirectory, manifestPath, manifest, stagedDirectory);
    if (id === GATEWAY_PLUGIN_ID) {
      // Widget bundles are mandatory gateway content and TikTools-owned.
      await stageGatewayWidgets(repositoryRoot, stagedDirectory);
    }
    await writeFile(join(stagedDirectory, 'plugin.json'), `${JSON.stringify(stagedManifest, null, 2)}\n`, 'utf8');
    // The hand copy is fast, but it does not pass through the installer.
    // Compile no-build Vue SFCs and dynamic styles explicitly into the staged
    // `.devcache`; without them the host serves 500s and the frame is blank.
    await compilePluginArtifacts(repositoryRoot, packageDirectory, stagedDirectory);
    console.log(`Staged development plugin ${id}.`);
    return true;
  } catch (error) {
    // A failed stage must not leave a directory without plugin.json behind:
    // the runtime otherwise scans it as a permanently invalid plugin on every
    // startup, even after the caller has already reported the package skipped.
    await rm(stagedDirectory, { recursive: true, force: true });
    throw error;
  }
}

async function stagePluginUi(
  packageDirectory: string,
  manifestPath: string,
  manifest: PluginManifest,
  stagedDirectory: string,
): Promise<void> {
  const ui = await buildPluginUi({ directory: packageDirectory, manifestPath, manifest, exec: run });
  if (ui) await cp(ui.source, join(stagedDirectory, dirname(ui.entry)), { recursive: true });
}

/**
 * Stages a napi-vm package: compiles the guest with the repository tsc,
 * stages each declared native package, and copies manifest + dist +
 * node_modules. Native sources prefer a sibling checkout of the native
 * package; when one is missing but the package declares `nativeLibs` with a
 * committed lockfile, the host binaries are fetched from their pinned
 * provider instead. Anything else skips the package with a warning.
 */
async function stageNapiVm(
  packageDirectory: string,
  manifestPath: string,
  manifest: PluginManifest,
  id: string,
  stagedDirectory: string,
): Promise<boolean> {
  console.log(`Building development plugin ${id}...`);
  await compileNapiVmGuest({ repositoryRoot, packageDirectory, manifestPath, exec: (command, args) => run(command, args) });
  const host = detectHostTarget();
  const native = await prepareNativeAddons({
    repositoryRoot,
    packageDirectory,
    manifestPath,
    manifest,
    host,
    target: host,
    profile: 'debug',
    cargo: (args) => run('node', [cargoWrapper, ...args], repositoryRoot, quietCargoEnvironment),
    exec: (command, args) => run(command, args),
  });
  if (native.status === 'unavailable') {
    // Development never fails startup over optional native sources: skip the package.
    const missing = native.missing[0] ?? 'the native package';
    console.log(
      `Skipping ${id}: native package source is missing ${siblingSourceDirectory(repositoryRoot, missing)} (clone ${missing} beside TikTools, or declare nativeLibs with native-libs.lock.json to fetch from).`,
    );
    return false;
  }

  await rm(stagedDirectory, { recursive: true, force: true });
  await mkdir(stagedDirectory, { recursive: true });
  await copyContent(packageDirectory, stagedDirectory, ['assets', 'dist', 'locales', 'node_modules']);
  await writeFile(join(stagedDirectory, 'plugin.json'), `${JSON.stringify(manifest, null, 2)}\n`, 'utf8');
  return true;
}

/**
 * Stage development plugins from the optional external plugin checkout.
 * A missing checkout, or one package that fails to build, never blocks
 * TikTools startup: it is reported and skipped.
 */
export async function prepareDevelopmentPlugins(): Promise<string> {
  // This root contains only generated packages. Never load removed or failed
  // packages left by an earlier checkout, including when staging is disabled.
  await rm(developmentPluginRoot, { recursive: true, force: true });
  await mkdir(developmentPluginRoot, { recursive: true });
  const pluginsRepository = await resolvePluginsRepository(repositoryRoot);
  if (!pluginsRepository) {
    console.log(
      `No external plugin checkout found; staging only first-party development plugins. ` +
        `Clone ${PLUGINS_REPO_NAME} beside TikTools or set ${PLUGINS_REPO_ENV} to stage the external examples.`,
    );
  }
  // Heavy plugins (local neural models) can be forced out of dev staging so
  // the host falls back to their installed release builds: debug glue cannot
  // meet inference timeouts on memory-tight machines.
  const devSkip = new Set(
    (process.env.TIKTOOLS_DEV_PLUGINS_SKIP ?? '')
      .split(',')
      .map((entry) => entry.trim())
      .filter(Boolean),
  );
  const devOnly = new Set(
    (process.env.TIKTOOLS_DEV_PLUGINS_ONLY ?? '')
      .split(',')
      .map((entry) => entry.trim())
      .filter(Boolean),
  );
  let prepared = 0;
  for (const source of await developmentPluginSources(repositoryRoot, pluginsRepository)) {
    const directory = source.packageDirectory;
    try {
      const manifest = JSON.parse(await readFile(join(directory, 'plugin.json'), 'utf8')) as { id?: string };
      if (devOnly.size > 0 && (!manifest.id || !devOnly.has(manifest.id))) continue;
      if (manifest.id && devSkip.has(manifest.id)) {
        console.log(`Skipping ${manifest.id}: listed in TIKTOOLS_DEV_PLUGINS_SKIP, using the installed package instead.`);
        continue;
      }
      if (await stagePlugin(source)) prepared += 1;
    } catch (error) {
      console.warn(`Skipping ${basename(directory)}: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  console.log(
    `Prepared ${prepared} development plugin${prepared === 1 ? '' : 's'} in ${developmentPluginRoot}`,
  );
  return developmentPluginRoot;
}
