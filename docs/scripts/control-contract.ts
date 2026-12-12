import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
const root = resolve(import.meta.dirname, '../..');
export const digest = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');
export async function contractSources(): Promise<Record<string, string>> {
  // Registry schemas also embed core/plugin/remote types. Conservatively track
  // Rust source changes rather than silently shipping stale generated tables.
  // Keep crate manifests, but exclude the workspace lockfile/root manifest:
  // Dependabot bumps otherwise require regenerating this docs contract even
  // when no RPC/CLI source or crate feature surface changed.
  const paths = execFileSync('git', ['ls-files', 'crates'], { cwd: root, encoding: 'utf8' }).trim().split('\n').filter((path) => path.endsWith('.rs') || path.endsWith('Cargo.toml'));
  const manifest = Bun.TOML.parse(await readFile(resolve(root, 'Cargo.toml'), 'utf8')) as {
    workspace: { dependencies: Record<string, { git?: string; rev?: string }> };
  };
  const { git, rev } = manifest.workspace.dependencies['tiktools-plugin-api'] ?? {};
  if (!git || !rev) throw new Error('The plugin API dependency must name a pinned Git revision.');
  const sources = await Promise.all(paths.sort().map(async (path) => {
    const bytes = await readFile(resolve(root, path));
    // Hash the checked-in text representation, not the platform checkout's EOLs.
    const normalized = Buffer.from(bytes.toString('utf8').replaceAll('\r\n', '\n'));
    return [path, digest(normalized)];
  }));
  // The SDK supplies types to the generated registry from outside the workspace.
  return Object.fromEntries([...sources, ['git:tiktools-plugin-api', digest(Buffer.from(`${git}#${rev}`))]]);
}
export async function checkControlContract(): Promise<void> {
  const provenance = JSON.parse(await readFile(resolve(root, 'docs/contracts/provenance.json'), 'utf8')) as { schemaSha256: string; cliHelpSha256?: string; sources: Record<string, string> };
  const staleCliHelp = provenance.cliHelpSha256 !== digest(await readFile(resolve(root, 'docs/contracts/cli-help.json')));
  if (provenance.schemaSha256 !== digest(await readFile(resolve(root, 'docs/contracts/control-api.json'))) || staleCliHelp || JSON.stringify(provenance.sources) !== JSON.stringify(await contractSources())) throw new Error('The versioned RPC/CLI reference is stale. Regenerate with bun docs/scripts/regenerate-control.ts after changing Rust sources. Normal docs builds do not run Cargo.');
}
