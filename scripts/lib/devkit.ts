import { statSync } from 'node:fs';
import { join } from 'node:path';

const quietCargoEnvironment = { TIKTOOLS_CARGO_WRAPPER_QUIET: '1' };
// Bump together with the devkit's ARTIFACT_PROTOCOL_VERSION when the artifact
// command or its output becomes incompatible with the development host.
const artifactProtocolVersion = '1';
const compatibleBinaries = new Map<string, string>();

function supportsArtifactProtocol(binary: string, cwd: string): boolean {
  const info = statSync(binary, { throwIfNoEntry: false });
  if (!info?.isFile()) return false;
  const fingerprint = `${info.ino}:${info.size}:${info.mtimeMs}:${info.ctimeMs}`;
  if (compatibleBinaries.get(binary) === fingerprint) return true;
  compatibleBinaries.delete(binary);

  // This only queries the binary itself, not Cargo's dependency graph or any
  // installed plugin. Cache it until Cargo or another checkout replaces it.
  try {
    const result = Bun.spawnSync({
      cmd: [binary, 'dev', 'artifact-protocol'],
      cwd,
      stdin: 'ignore',
      stdout: 'pipe',
      stderr: 'ignore',
      timeout: 5_000,
    });
    if (!result.success || result.stdout.toString().trim() !== artifactProtocolVersion) return false;
    compatibleBinaries.set(binary, fingerprint);
    return true;
  } catch {
    return false;
  }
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

function ensureDevkitBinary(repositoryRoot: string): string {
  const name = process.platform === 'win32' ? 'tiktools-plugin.exe' : 'tiktools-plugin';
  const target = join(repositoryRoot, 'target');
  const binary = join(target, 'debug', name);
  if (!supportsArtifactProtocol(binary, repositoryRoot)) {
    console.log('Building plugin devkit...');
    run('node', [
      join(repositoryRoot, 'scripts', 'cargo-with-linker.mjs'), 'build', '--locked',
      '-p', 'tiktools-plugin-devkit', '--bin', 'tiktools-plugin', '--target-dir', target,
    ], repositoryRoot);
    if (!supportsArtifactProtocol(binary, repositoryRoot)) {
      throw new Error(`Plugin devkit build did not produce an executable with artifact protocol ${artifactProtocolVersion}: ${binary}`);
    }
  }
  return binary;
}

export async function compilePluginArtifacts(
  repositoryRoot: string,
  packageDirectory: string,
  stagedDirectory: string,
): Promise<void> {
  const devkit = ensureDevkitBinary(repositoryRoot);
  run(devkit, ['dev', 'compile-artifacts', packageDirectory, '--staged', stagedDirectory], repositoryRoot);
}
