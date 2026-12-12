import { expect, test } from 'bun:test';
import { relative, resolve, sep } from 'node:path';
import { scopeForPaths } from '../../scripts/ci-scope.mjs';

test('changes to every local runtime input of the docs validators select the docs job', async () => {
  const root = resolve(import.meta.dir, '../..');
  const tests = new Bun.Glob('docs/scripts/**/*.test.{ts,mjs}').scanSync({ cwd: root });
  const bundle = await Bun.build({
    root,
    entrypoints: ['docs/scripts/check.ts', ...tests].map(path => resolve(root, path)),
    target: 'bun',
    packages: 'external',
    metafile: true,
    write: false,
  });
  const inputs = Object.keys(bundle.metafile.inputs).map(path => relative(root, resolve(path)).split(sep).join('/'));
  expect(inputs).toContain('src/web/shared/api/control-wire.ts');
  expect(inputs.filter(path => !scopeForPaths([path]).docs)).toEqual([]);
});
