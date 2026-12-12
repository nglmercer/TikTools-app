import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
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
const SKIP_DIRS = new Set(['.git', 'target', 'node_modules', 'dist']);

export function classifyPath(relativePath: string): string {
  if (ALLOWLIST_EXACT.has(relativePath)) return 'allowlist-exact';
  if (/^docs\/content\/[^/]+\/releases\/4\./.test(relativePath)) return 'allowlist-versioned-notes';
  if (relativePath.startsWith('docs/internal/archive/')) return 'allowlist-archive';
  return 'violation';
}

export function auditRoot(root: string): { counts: Record<string, number>; violations: string[] } {
  const counts: Record<string, number> = {};
  const violations: string[] = [];
  const walk = (dir: string): void => {
    for (const entry of readdirSync(dir)) {
      const path = join(dir, entry);
      if (statSync(path).isDirectory()) {
        if (!SKIP_DIRS.has(entry)) walk(path);
        continue;
      }
      const bytes = readFileSync(path);
      if (bytes.subarray(0, 8192).includes(0)) continue;
      const text = bytes.toString('utf8');
      const relativePath = relative(root, path).split('\\').join('/');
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
  };
  walk(root);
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
