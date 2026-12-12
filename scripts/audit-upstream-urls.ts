import { execFileSync } from 'node:child_process';
import { existsSync, lstatSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// The repository moved nglmercer -> memelser -> RemakeLive. Canonical links
// must use RemakeLive; the previous owners stay trusted only where the data
// is historical by construction (pinned migration snapshots, archive docs,
// versioned release notes) or is checked in as a historical feed fixture.
const PATTERNS = [
  /github\.com\/(?:nglmercer|memelser)\/TikTools-app/gi,
  /(?:nglmercer|memelser)\.github\.io\/TikTools-app/gi,
  /api\.github\.com\/repos\/(?:nglmercer|memelser)\/TikTools-app/gi,
  /raw\.githubusercontent\.com\/(?:nglmercer|memelser)\/TikTools-app/gi,
];
const ALLOWLIST_EXACT = new Set([
  'docs/migration-map.json',
  'docs/inventory.json',
  'docs/internal/archive/PROVENANCE.json',
  'docs/scripts/migration.ts',
  'docs/scripts/migration.test.ts',
  'tests/rust/tiktools-app-update/manifest.rs',
  'crates/tiktools-app-update/src/manifest.rs',
  'scripts/audit-upstream-urls.ts',
]);


export function classifyPath(relativePath: string): string {
  if (ALLOWLIST_EXACT.has(relativePath)) return 'allowlist-exact';
  if (/^docs\/content\/[^/]+\/releases\/4\./.test(relativePath)) return 'allowlist-versioned-notes';
  if (relativePath.startsWith('docs/internal/archive/')) return 'allowlist-archive';
  return 'violation';
}

export function auditRoot(root: string): { counts: Record<string, number>; violations: string[] } {
  const counts: Record<string, number> = {};
  const violations: string[] = [];
  // Audit the working tree, including new source files, without traversing
  // ignored build outputs, submodules or symlinks outside the checkout.
  const files = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], {
    cwd: root, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024,
  });
  for (const relativePath of files.split('\0')) {
    if (!relativePath) continue;
    const path = join(root, relativePath);
    if (!existsSync(path) || !lstatSync(path).isFile()) continue;
    const bytes = readFileSync(path);
    if (bytes.subarray(0, 8192).includes(0)) continue;
    const text = bytes.toString('utf8');
    for (const pattern of PATTERNS) {
      for (const match of text.matchAll(pattern)) {
        const bucket = classifyPath(relativePath);
        counts[bucket] = (counts[bucket] ?? 0) + 1;
        if (bucket === 'violation') {
          const line = text.slice(0, match.index).split('\n').length;
          violations.push(`${relativePath}:${line}: ${match[0]}`);
        }
      }
    }
  }
  return { counts, violations };
}

const isMain = process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href;
if (isMain) {
  const root = resolve(process.argv[2] ?? fileURLToPath(new URL('..', import.meta.url)));
  const { counts, violations } = auditRoot(root);
  console.log(`upstream-url audit for ${root}`);
  console.log(`matches by bucket: ${JSON.stringify(counts)}`);
  console.log(`violations: ${violations.length}`);
  for (const violation of violations) console.log(`  ${violation}`);
  if (violations.length) process.exitCode = 1;
}
