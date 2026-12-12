import { test } from 'node:test';
import assert from 'node:assert/strict';
import { eventComparison, fullScope, scopeForPaths, selectScope } from '../../../scripts/ci-scope.mjs';

test('content, translations and checker changes run only documentation checks', () => {
  for (const path of ['docs/content/es/user/live/feed.md', 'docs/scripts/check.ts', 'docs/locales.ts', 'docs/package.json']) {
    const { docs, ...other } = scopeForPaths([path]);
    assert.equal(docs, true);
    assert.ok(Object.values(other).every(value => !value));
  }
});

test('recipe parsers select the docs tests alongside the frontend', () => {
  for (const name of ['rule-templates', 'rule-profiles']) {
    const scope = scopeForPaths([`src/web/entities/rule-template/lib/${name}.ts`]);
    assert.deepEqual(scope, { ...scopeForPaths([]), frontend: true, docs: true });
  }
  assert.equal(scopeForPaths(['src/web/entities/other/example.ts']).docs, false);
});

test('demo and guided help changes check documentation alongside the frontend', () => {
  for (const path of ['src/web/demo/tours.ts', 'src/web/features/guided-help/tours/index.ts', 'docs/examples/ButtonsExample.vue']) {
    const scope = scopeForPaths([path]);
    assert.equal(scope.docs, true);
    assert.equal(scope.frontend, true);
    assert.equal(scope.rust, false);
  }
});

test('readme and unrelated frontend changes skip documentation checks', () => {
  assert.equal(scopeForPaths(['README.md', 'src/web/app/main.ts']).docs, false);
});

test('real Vue, demo and browser tests keep the frontend gate', () => {
  for (const path of ['src/web/app/main.ts', 'src/web/demo/main.ts', 'docs/examples/ButtonsExample.vue', 'tests/site/demo.spec.ts', 'vitest.config.ts', 'vite.demo.config.ts']) {
    const scope = scopeForPaths([path]); assert.equal(scope.frontend, true); assert.equal(scope.rust, false);
  }
});
test('native sources, build scripts, lockfiles and unknown paths preserve every gate', () => {
  for (const path of ['crates/tiktools-core/src/lib.rs', 'Cargo.toml', 'Cargo.lock', 'bun.lock', 'package.json', 'scripts/task.ts', '.github/workflows/ci.yml', 'new-build-system.toml']) assert.deepEqual(scopeForPaths([path]), fullScope());
});
test('mixed changes, deletions and renames cannot hide a native change', () => {
  assert.deepEqual(scopeForPaths(['docs/content/en/index.md', 'src/web/App.vue', 'crates/removed.rs']), fullScope());
  assert.deepEqual(scopeForPaths(['../bad', 'docs/index.md']), fullScope());
});
test('manual full/native/frontend modes and unreliable comparisons are explicit', () => {
  assert.deepEqual(selectScope({ eventName: 'push' }), fullScope());
  assert.deepEqual(selectScope({ eventName: 'workflow_dispatch', suite: 'full', changedPaths: [] }), fullScope());
  assert.deepEqual(
    selectScope({ eventName: 'workflow_dispatch', suite: 'docs' }),
    scopeForPaths(['docs/content/en/index.md']),
  );
  assert.equal(selectScope({ eventName: 'workflow_dispatch', suite: 'native' }).rust, true);
  assert.equal(selectScope({ eventName: 'workflow_dispatch', suite: 'frontend' }).rust, false);
  assert.deepEqual(selectScope({ eventName: 'push', forceFull: true, changedPaths: ['docs/index.md'] }), fullScope());
});
test('PR selection compares the tested merge to its base, excluding unrelated base changes', () => {
  const event = { pull_request: { base: { sha: 'base' }, head: { sha: 'outdated-branch' } } };
  assert.deepEqual(eventComparison('pull_request', event, 'merge'), { base: 'base', head: 'merge' });
  assert.equal(eventComparison('pull_request', event).head, undefined);
});

test('push selection uses the complete push range and dispatch has no comparison', () => {
  assert.deepEqual(eventComparison('push', { before: 'before', after: 'after' }), { base: 'before', head: 'after' });
  assert.equal(eventComparison('workflow_dispatch', {}), null);
});
