import { expect, test } from 'bun:test';
import { copyFile, mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { withTemporaryDirectory } from '../../../scripts/lib/fs-artifacts.ts';

const root = resolve(import.meta.dir, '../../..');

// The simulated libtest executable is a POSIX shell script.
async function runFallback(filter: string) {
  return withTemporaryDirectory('rust-fallback-', async directory => {
    await mkdir(join(directory, 'scripts/lib'), { recursive: true });
    for (const file of ['scripts/rust-test-sharded.ts', 'scripts/lib/test-shards.ts']) {
      await copyFile(join(root, file), join(directory, file));
    }
    const executable = join(directory, 'fixture');
    await writeFile(executable, '#!/bin/sh\necho "sample: test"\n', { mode: 0o755 });
    const artifact = {
      reason: 'compiler-artifact',
      profile: { test: true },
      executable,
      manifest_path: join(directory, 'Cargo.toml'),
      target: { name: 'fixture', src_path: join(directory, 'src/lib.rs') },
    };
    const cargo = `console.log(process.argv.includes('--doc') ? 'ran doctests' : ${JSON.stringify(JSON.stringify(artifact))});`;
    await writeFile(join(directory, 'scripts/cargo-with-linker.mjs'), cargo);
    const child = Bun.spawnSync([process.execPath, 'scripts/rust-test-sharded.ts'], {
      cwd: directory,
      env: { ...process.env, TIKTOOLS_RUST_TEST_SHARDS: '0', TIKTOOLS_RUST_TEST_FILTER: filter },
    });
    return { code: child.exitCode, output: child.stdout.toString() + child.stderr.toString() };
  });
}

test.skipIf(process.platform === 'win32')('reports the explicit filter when it selects no Rust binaries', async () => {
  const result = await runFallback('missing-target');
  expect(result.code).not.toBe(0);
  expect(result.output).toContain('TIKTOOLS_RUST_TEST_FILTER=missing-target');
  expect(result.output).not.toContain('ran doctests');
});

test.skipIf(process.platform === 'win32')('runs the matching binary without doctests when filtered', async () => {
  const result = await runFallback('fixture');
  expect(result.code).toBe(0);
  expect(result.output).toContain('ok   fixture');
  expect(result.output).not.toContain('ran doctests');
});

test.skipIf(process.platform === 'win32')('runs binaries and doctests when unfiltered', async () => {
  const result = await runFallback('');
  expect(result.code).toBe(0);
  expect(result.output).toContain('ok   fixture');
  expect(result.output).toContain('ran doctests');
});
