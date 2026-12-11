import { expect, test } from 'bun:test';
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const repo = resolve(import.meta.dir, '../../../..');
const pluginId = 'tiktools.twitch';

// Run prepare-plugins, which calls the same staging code as development
// startup. The fixture Cargo wrapper and POSIX devkit are separate processes.
const shell = (args: string): string => `#!/bin/sh
set -eu
${args}
`;

const staleDevkit = shell(`
printf '%s\\n' 'error: --into is required' >&2
printf '%s\\n' 'tiktools-plugin dev stage [dir] --into <dev-plugins-dir>' >&2
printf '%s\\n' 'tiktools-plugin dev watch [dir] --into <dev-plugins-dir>' >&2
exit 1
`);

const currentDevkit = shell(`
case "$1 $2" in
  'dev artifact-protocol')
    printf '%s\\n' probe >> "$DEVKIT_TEST_LOG"
    printf '%s\\n' 1
    ;;
  'dev compile-artifacts')
    test "$4" = --staged
    test -f "$5/plugin.json"
    mkdir -p "$5/.devcache"
    cp "$3/ui/index.html" "$5/.devcache/compiled.html"
    printf '%s\\n' compile >> "$DEVKIT_TEST_LOG"
    ;;
  *)
    exit 2
    ;;
esac
`);

const fixtureCargoWrapper = `
import { chmodSync, copyFileSync, existsSync, appendFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
const args = process.argv.slice(2);
const value = (key) => args[args.indexOf(key) + 1];
if (args[0] !== 'build') throw new Error('unexpected Cargo command');
if (value('--bin') === 'tiktools-twitch-plugin') {
  if (!existsSync(join(value('--target-dir'), 'debug', 'tiktools-twitch-plugin'))) {
    throw new Error('missing Twitch fixture executable');
  }
} else if (value('--bin') === 'tiktools-plugin') {
  if (!args.includes('--locked') || value('--target-dir') !== resolve('target')) {
    throw new Error('devkit build must use the locked workspace target');
  }
  appendFileSync(process.env.DEVKIT_TEST_LOG, 'rebuild\\n');
  if (process.env.DEVKIT_TEST_BUILD_OLD !== '1') {
    const output = join(value('--target-dir'), 'debug', 'tiktools-plugin');
    copyFileSync('test-current-devkit', output);
    chmodSync(output, 0o755);
  }
} else {
  throw new Error('unexpected Cargo target ' + value('--bin'));
}
`;

async function fixture(initialDevkit: string | undefined) {
  const root = await mkdtemp(join(tmpdir(), 'tiktools-devkit-'));
  const debug = join(root, 'target', 'debug');
  const file = join(debug, 'tiktools-plugin');
  const log = join(root, 'test-devkit.log');
  const staged = join(root, '.dev-plugins', pluginId);
  try {
    await cp(join(repo, 'scripts'), join(root, 'scripts'), { recursive: true });
    await cp(join(repo, 'examples', 'plugin-twitch'), join(root, 'examples', 'plugin-twitch'), { recursive: true });
    await mkdir(debug, { recursive: true });
    await writeFile(join(debug, 'tiktools-twitch-plugin'), shell('exit 0'), { mode: 0o755 });
    await writeFile(join(root, 'scripts', 'cargo-with-linker.mjs'), fixtureCargoWrapper);
    await writeFile(join(root, 'test-current-devkit'), currentDevkit, { mode: 0o755 });
    if (initialDevkit !== undefined) await writeFile(file, initialDevkit, { mode: 0o755 });
    await writeFile(log, '');
    return { root, staged, log };
  } catch (error) {
    await rm(root, { recursive: true, force: true });
    throw error;
  }
}

function prepare(root: string, log: string, env: NodeJS.ProcessEnv = {}): string {
  const run = Bun.spawnSync({
    cmd: [process.execPath, 'scripts/task.ts', 'prepare-plugins'],
    cwd: root,
    stdout: 'pipe',
    stderr: 'pipe',
    timeout: 10_000,
    env: {
      ...process.env,
      TIKTOOLS_PLUGINS_REPO: 'off',
      TIKTOOLS_DEV_PLUGINS_ONLY: pluginId,
      TIKTOOLS_DEV_PLUGINS_SKIP: '',
      DEVKIT_TEST_LOG: log,
      ...env,
    },
  });
  const output = run.stdout.toString() + run.stderr.toString();
  expect(run.exitCode, output).toBe(0);
  return output;
}

test.skipIf(process.platform === 'win32')('rebuilds the old devkit for Twitch only on the first start', async () => {
  const { root, staged, log } = await fixture(staleDevkit);
  try {
    expect(prepare(root, log)).toContain('Prepared 1 development plugin');
    expect(await readFile(join(staged, '.devcache', 'compiled.html'), 'utf8')).toContain('<!doctype html>');
    expect(prepare(root, log)).toContain('Prepared 1 development plugin');
    expect(await readFile(log, 'utf8')).toBe('rebuild\nprobe\ncompile\nprobe\ncompile\n');
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test.skipIf(process.platform === 'win32')('builds a missing devkit before staging Twitch', async () => {
  const { root, log } = await fixture(undefined);
  try {
    expect(prepare(root, log)).toContain('Prepared 1 development plugin');
    expect(await readFile(log, 'utf8')).toBe('rebuild\nprobe\ncompile\n');
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test.skipIf(process.platform === 'win32')('reports a build that still produces an incompatible devkit', async () => {
  const { root, log } = await fixture(staleDevkit);
  try {
    const output = prepare(root, log, { DEVKIT_TEST_BUILD_OLD: '1' });
    expect(output).toContain('Plugin devkit build did not produce an executable with artifact protocol 1');
    expect(output).toContain('Prepared 0 development plugins');
    expect(await readFile(log, 'utf8')).toBe('rebuild\n');
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
