import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { globSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

test('both CI builds invalidate browser assets when the pinned SDK changes', (t) => {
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
  const lock = join(root, 'bun.lock');
  const fingerprint = () => {
    const hash = createHash('sha256');
    for (const path of globSync(patterns, { cwd: root, withFileTypes: true })) {
      if (path.isFile()) hash.update(readFileSync(join(path.parentPath, path.name)));
    }
    return hash.digest('hex');
  };
  writeFileSync(lock, 'original');
  const initial = fingerprint();
  writeFileSync(lock, 'changed');
  assert.notEqual(fingerprint(), initial);
  writeFileSync(lock, 'original');
  assert.equal(fingerprint(), initial);
});
