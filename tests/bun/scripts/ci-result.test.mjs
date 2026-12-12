import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { requireSelectedChecks } from '../../../scripts/ci-result.mjs';
import { fullScope, scopeForPaths, selectScope } from '../../../scripts/ci-scope.mjs';

const jobByOutput = { pluginRuntime: 'plugin-runtime' };

function dependencyResults(scope = fullScope()) {
  const outputs = {};
  const jobs = { changes: { result: 'success', outputs } };
  for (const [name, selected] of Object.entries(scope)) {
    outputs[name] = String(selected);
    jobs[jobByOutput[name] ?? name] = { result: selected ? 'success' : 'skipped' };
  }
  return jobs;
}

test('accepts full, docs-only and explicitly selected CI plans', () => {
  const docs = scopeForPaths(['docs/content/es/user/live/feed.md']);
  assert.doesNotThrow(() => requireSelectedChecks(dependencyResults(docs)));
  assert.doesNotThrow(() => requireSelectedChecks(dependencyResults()));
  for (const suite of ['docs', 'frontend', 'native', 'full']) {
    const scope = selectScope({ eventName: 'workflow_dispatch', suite });
    assert.doesNotThrow(() => requireSelectedChecks(dependencyResults(scope)));
  }
});

test('fails when a selected Rust job is skipped, failed, cancelled or absent', () => {
  for (const state of ['skipped', 'failure', 'cancelled', undefined]) {
    const jobs = dependencyResults();
    jobs.rust.result = state;
    assert.throws(() => requireSelectedChecks(jobs), /rust: expected success/);
  }
});

test('fails when either selected native matrix lane is unsuccessful', () => {
  for (const lane of ['plugin-runtime', 'desktop']) {
    for (const result of ['failure', 'cancelled', 'skipped']) {
      const jobs = dependencyResults();
      jobs[lane].result = result;
      assert.throws(() => requireSelectedChecks(jobs), new RegExp(`${lane}: expected success`));
    }
  }
});

test('rejects unexpected execution of an unselected job', () => {
  const jobs = dependencyResults(scopeForPaths(['docs/index.md']));
  jobs.rust.result = 'success';
  assert.throws(() => requireSelectedChecks(jobs), /rust: expected skipped, got success/);
});

test('fails closed when selector results or outputs are invalid', () => {
  const jobs = dependencyResults();
  jobs.changes.result = 'failure';
  assert.throws(() => requireSelectedChecks(jobs), /changes: expected success/);
  jobs.changes.result = 'success';
  for (const output of [undefined, '', 'yes', true]) {
    jobs.changes.outputs.pluginRuntime = output;
    assert.throws(() => requireSelectedChecks(jobs), /invalid selection output pluginRuntime/);
  }
});

test('unexpected dependencies cannot silently bypass the gate', () => {
  const jobs = dependencyResults();
  jobs.newLane = { result: 'skipped' };
  assert.throws(() => requireSelectedChecks(jobs), /Unexpected CI dependency: newLane/);
});

test('the workflow preserves the required check and runs the tested entry point', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  const gate = workflow.split('\n  result:\n')[1];
  assert.match(gate, /name: CI checks\s+if: always\(\)/);
  assert.match(gate, /RESULTS: \$\{\{ toJSON\(needs\) \}\}/);
  assert.match(gate, /run: node scripts\/ci-result\.mjs/);
  assert.ok(workflow.includes('tests/bun/scripts/ci-result.test.mjs'));
  const jobs = dependencyResults();
  jobs.rust.result = 'skipped';
  const result = spawnSync(process.execPath, ['scripts/ci-result.mjs'], {
    env: { ...process.env, RESULTS: JSON.stringify(jobs) }, encoding: 'utf8',
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /rust: expected success, got skipped/);
});
