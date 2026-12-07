import { stat } from 'node:fs/promises';
import { join } from 'node:path';

const quietCargoEnvironment = { TIKTOOLS_CARGO_WRAPPER_QUIET: '1' };

async function exists(path: string): Promise<boolean> {
  return stat(path).then(() => true, () => false);
}

function run(command: string, args: string[], cwd: string): void {
  const result = Bun.spawnSync({
    cmd: [command, ...args],
    cwd,
    env: { ...process.env, ...quietCargoEnvironment },
    stdout: 'inherit',
    stderr: 'inherit',
  });
  if (!result.success) throw new Error(`${command} ${args.join(' ')} exited with code ${result.exitCode}`);
}

export async function ensureDevkitBinary(repositoryRoot: string): Promise<string> {
  const name = process.platform === 'win32' ? 'tiktools-plugin.exe' : 'tiktools-plugin';
  const binary = join(repositoryRoot, 'target', 'debug', name);
  if (!await exists(binary)) {
    console.log('Building plugin devkit...');
    run('node', [join(repositoryRoot, 'scripts', 'cargo-with-linker.mjs'), 'build', '-p', 'tiktools-plugin-devkit', '--bin', 'tiktools-plugin'], repositoryRoot);
  }
  return binary;
}

export async function compilePluginArtifacts(
  repositoryRoot: string,
  packageDirectory: string,
  stagedDirectory: string,
): Promise<void> {
  const devkit = await ensureDevkitBinary(repositoryRoot);
  run(devkit, ['dev', 'compile-artifacts', packageDirectory, '--staged', stagedDirectory], repositoryRoot);
}
