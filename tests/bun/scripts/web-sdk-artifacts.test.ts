import { expect, test } from 'bun:test';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const root = resolve(import.meta.dir, '../../..');
const vendor = 'vendor/tiktools-plugin-sdk';
const names = ['@tiktools/plugin-sdk', '@tiktools/plugin-ui'] as const;
type PackageName = typeof names[number];

test('the release source carries the original pinned SDK bytes', () => {
  interface Archive {
    file: string;
    sha256: string;
  }
  const provenance: {
    revision: string;
    packages: Record<PackageName, Archive>;
  } = JSON.parse(readFileSync(resolve(root, vendor, 'provenance.json'), 'utf8'));
  const manifest: { devDependencies: Record<PackageName, string> } =
    JSON.parse(readFileSync(resolve(root, 'package.json'), 'utf8'));
  const lock: { packages: Record<PackageName, [string, unknown, string]> } = JSON.parse(
    JSON.stringify(Bun.JSONC.parse(readFileSync(resolve(root, 'bun.lock'), 'utf8'))),
  );
  const scaffold = readFileSync(resolve(root, 'crates/tiktools-plugin-devkit/src/scaffold.rs'), 'utf8');

  expect(provenance.revision).toMatch(/^[a-f0-9]{40}$/u);
  expect(Object.keys(provenance.packages).sort()).toEqual([...names].sort());
  for (const name of names) {
    const { file, sha256 } = provenance.packages[name];
    const path = `${vendor}/${file}`;
    const archive = readFileSync(resolve(root, path));
    const integrity = createHash('sha512').update(archive).digest('base64');
    expect(createHash('sha256').update(archive).digest('hex')).toBe(sha256);
    expect(manifest.devDependencies[name]).toBe(`file:${path}`);
    expect(lock.packages[name][0]).toBe(`${name}@${path}`);
    expect(lock.packages[name][2]).toBe(`sha512-${integrity}`);
    expect(scaffold).toContain(`/tiktools-plugin-sdk/${provenance.revision}/distribution/${file}`);
  }
});
