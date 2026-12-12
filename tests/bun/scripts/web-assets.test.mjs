import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { globSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

test('both CI builds invalidate browser assets on a workspace-only change', (t) => {
  const ci = readFileSync('.github/workflows/ci.yml', 'utf8');
  for (const job of ['frontend', 'rust']) {
    const steps = ci.split(`\n  ${job}:\n`)[1]?.split(/\n  [\w-]+:\n/)[0];
    assert.ok(steps?.includes('uses: ./.github/actions/web-assets'));
  }
  const action = readFileSync('.github/actions/web-assets/action.yml', 'utf8');
  const inputs = action.match(/key: dist-web-.*hashFiles\(([^)]+)\)/)?.[1];
  assert.ok(inputs);
  const patterns = Array.from(inputs.matchAll(/'([^']+)'/g), match => match[1]);
  const root = mkdtempSync(join(tmpdir(), 'web-assets-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const tour = join(root, 'packages/plugin-ui/src/tour');
  mkdirSync(tour, { recursive: true });
  const fingerprint = () => {
    const hash = createHash('sha256');
    for (const path of globSync(patterns, { cwd: root, withFileTypes: true })) {
      if (path.isFile()) hash.update(readFileSync(join(path.parentPath, path.name)));
    }
    return hash.digest('hex');
  };
  writeFileSync(join(tour, 'start.ts'), 'original');
  const initial = fingerprint();
  writeFileSync(join(tour, 'start.ts'), 'changed');
  assert.notEqual(fingerprint(), initial);
  writeFileSync(join(tour, 'start.ts'), 'original');
  assert.equal(fingerprint(), initial);
});
