import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { eventComparison, fullScope, scopeForPaths, selectScope, shouldCheckLiveFeed, shouldCheckPluginTimeoutFixture } from '../../../scripts/ci-scope.mjs';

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

test('release workflows, the feed verifier and its CI test select the feed check', () => {
  const paths = [
    '.github/workflows/ci.yml',
    '.github/workflows/feed.yml',
    '.github/workflows/release.yml',
    '.github/workflows/release-recover.yml',
    'scripts/ci-scope.mjs',
    'scripts/verify-live-feed.sh',
    'tests/bun/scripts/ci-scope.test.mjs',
    'tests/shell/verify-live-feed.sh',
  ];
  for (const eventName of ['pull_request', 'push']) {
    for (const path of paths) {
      assert.equal(shouldCheckLiveFeed({ eventName, changedPaths: ['README.md', path] }), true, path);
    }
  }
});

test('the feed check skips changes outside its inputs and preserves the six job gates', () => {
  const unrelated = ['docs/index.md', 'src/web/App.vue', 'crates/example.rs', '.github/workflows/site.yml'];
  assert.equal(shouldCheckLiveFeed({ eventName: 'pull_request', changedPaths: unrelated }), false);
  assert.equal(shouldCheckLiveFeed({ eventName: 'push', changedPaths: [] }), false);
  assert.deepEqual(scopeForPaths(['.github/workflows/release.yml']), fullScope());
  assert.deepEqual(scopeForPaths(['tests/shell/verify-live-feed.sh']), scopeForPaths([]));
  assert.deepEqual(scopeForPaths(['tests/shell/verify-live-feed.sh', 'crates/example.rs']), fullScope());
});

test('the feed check runs on a full or unknown comparison, not an explicit unrelated manual suite', () => {
  assert.equal(shouldCheckLiveFeed({ eventName: 'pull_request' }), true);
  assert.equal(shouldCheckLiveFeed({ eventName: 'push', changedPaths: ['../bad'] }), true);
  assert.equal(shouldCheckLiveFeed({ eventName: 'workflow_call', forceFull: true, changedPaths: [] }), true);
  assert.equal(shouldCheckLiveFeed({ eventName: 'workflow_dispatch', suite: 'full' }), true);
  for (const suite of ['docs', 'frontend', 'native']) {
    assert.equal(shouldCheckLiveFeed({ eventName: 'workflow_dispatch', suite }), false);
  }
});

test('the workflow runs the bounded feed regression inside the selector job', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  const changes = workflow.split('\n  changes:\n')[1].split('\n  docs:\n')[0];
  assert.match(changes, /if: steps\.scope\.outputs\.checkLiveFeed != 'false'/);
  assert.match(changes, /timeout-minutes: 1\s+run: bash tests\/shell\/verify-live-feed\.sh/);
});

test('Windows fixture stress only applies when the process implementation changed', () => {
  const fixture = 'crates/tiktools-plugin-loader/src/process.rs';
  assert.equal(shouldCheckPluginTimeoutFixture({ changedPaths: [fixture, 'docs/internal/forge/workflows.md'] }), true);
  assert.equal(shouldCheckPluginTimeoutFixture({ changedPaths: ['crates/tiktools-plugin-loader/src/lib.rs'] }), false);
  assert.equal(shouldCheckPluginTimeoutFixture({}), false);
  for (const suite of ['docs', 'frontend']) {
    assert.equal(shouldCheckPluginTimeoutFixture({ suite, changedPaths: [fixture] }), false);
  }
});

test('the bounded Windows fixture stress precedes existing full runtime tests', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  const pluginRuntime = workflow.split('\n  plugin-runtime:\n')[1].split('\n  desktop:\n')[0];
  const [stress, normal] = pluginRuntime.split('      - name: Test plugin loader and Node-API host');
  assert.match(stress, /if: runner\.os == 'Windows' && needs\.changes\.outputs\.checkPluginTimeoutFixture == 'true'\s+timeout-minutes: 5/);
  assert.match(stress, /leak-timeout = \{ period = "200ms", result = "fail" \}/);
  assert.match(stress, /--no-tests fail --retries 0 --stress-count 10 -E 'test\(=process::tests::timed_out_call_fails_open_and_leaves_the_child_for_reclaim\)'/);
  assert.match(normal, /nextest run -p tiktools-plugin-loader --locked\s+node .* test -p tiktools-plugin-loader --locked --doc/);
});
