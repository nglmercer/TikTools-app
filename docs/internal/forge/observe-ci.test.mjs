import { test } from 'node:test';
import assert from 'node:assert/strict';
import { comparisonMismatches, observeJob } from './observe-ci.mjs';

const run = { id: 7, head_sha: 'abc', event: 'pull_request', run_attempt: 1 };
const date = (second) => `2026-12-12T00:00:${second}Z`;
const at = (second, text) => `2026-12-12T00:00:${second}Z ${text}`;
const step = (name, start, end, conclusion = 'success') => ({
  name, started_at: date(start), completed_at: date(end), conclusion,
});
const job = {
  id: 17, name: 'msrv', conclusion: 'success', run_attempt: 1, started_at: date('01'), completed_at: date('27'),
  steps: [
    step('Cache Cargo dependencies and build output', '05', '10'),
    step('Check workspace on MSRV', '10', '15'),
    step('Test client and CLI on MSRV', '15', '25'),
    step('Post Cache Cargo dependencies and build output', '25', '27'),
  ],
};
const key = 'cargo-v3-msrv-Linux-X64-1.100.0-aaa';
const logs = (restore = key) => [
  '\uFEFF' + at('01.7000', 'Image: ubuntu-24.04'),
  at('01.7010', 'Version: 20261129.29.1'),
  at('05.0800', 'Cache Size: ~0 MB (100 B)'), // Previous action, same API second.
  at('05.6000', `  key: ${key}`),
  restore ? at('06.1000', 'Cache Size: ~2 GB (2231800208 B)') : at('06.1000', `Cache not found for input keys: ${key}`),
  restore ? at('10.9200', `\u001b[32mCache restored from key: ${restore}\u001b[0m`) : '',
  at('14.3500', '    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.15s'),
  at('23.0900', '    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.09s'),
  restore === key ? '' : at('26.0000', `Cache saved with key: ${key}`),
].join('\n');

test('identifies exact restore and avoids borrowing cache bytes from the preceding action', () => {
  const row = observeJob(run, job, logs());
  assert.deepEqual(row.image, ['ubuntu-24.04', '20261129.29.1']);
  assert.equal(row.seconds, 26);
  assert.deepEqual(row.cache, {
    state: 'exact', key, restoredKey: key, bytes: 2231800208,
    action: 'Cache Cargo dependencies and build output', seconds: 5, saved: false, saveSeconds: null,
  });
  assert.deepEqual(row.phases['Check workspace on MSRV'].cargo, [{ profile: 'dev', elapsed: '4.15s' }]);
  assert.deepEqual(row.phases['Test client and CLI on MSRV'].cargo, [{ profile: 'test', elapsed: '8.09s' }]);
});

test('distinguishes fallback, cold, and unverified restore metadata', () => {
  assert.equal(observeJob(run, job, logs(key.replace('aaa', 'bbb'))).cache.state, 'fallback');
  assert.equal(observeJob(run, job, logs(null)).cache.state, 'miss');
  assert.equal(observeJob(run, job, logs(null)).cache.bytes, null);
  assert.equal(observeJob(run, job, logs(null)).cache.saveSeconds, 2);
  assert.equal(observeJob(run, job, '').cache.state, 'unknown');
});

test('rejects incomparable timing pairs rather than calling them regressions', () => {
  const row = observeJob(run, job, logs());
  assert.deepEqual(comparisonMismatches(row, row), []);
  assert.deepEqual(comparisonMismatches(row, observeJob({ ...run, event: 'push' }, job, logs())), ['event']);
  assert.ok(comparisonMismatches(row, observeJob(run, job, '')).includes('incomplete Cargo cache evidence'));
  assert.ok(comparisonMismatches(row, observeJob(run, { ...job, conclusion: 'failure' }, logs())).includes('non-successful job'));
  const missing = observeJob(run, { ...job, steps: job.steps.slice(0, 2) }, logs());
  assert.ok(comparisonMismatches(row, missing).includes('missing/suspended phase: Test client and CLI on MSRV'));
});

test('requires completed durations and rejects mismatched run and job attempts', () => {
  const complete = observeJob(run, job, logs());
  const olderAttempt = observeJob({ ...run, run_attempt: 2 }, job, logs());
  assert.ok(comparisonMismatches(complete, olderAttempt).includes('job from a different attempt than its run snapshot'));
  const noDuration = { ...job, steps: job.steps.map((row, i) => i === 2 ? { ...row, completed_at: null } : row) };
  assert.ok(comparisonMismatches(complete, observeJob(run, noDuration, logs())).includes('missing phase duration: Test client and CLI on MSRV'));
});

test('attributes Cargo completions once around a fractional runner marker', () => {
  const input = [
    at('10.9501', '##[group]Run node scripts/cargo-with-linker.mjs +1.100.0 check --workspace --locked'),
    at('10.9502', '##[endgroup]'),
    at('15.0501', '    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.10s'),
    at('15.0502', '##[group]Run node scripts/cargo-with-linker.mjs +1.100.0 test -p tiktools-client -p tiktools-cli --locked'),
    at('15.0503', '##[endgroup]'),
    at('15.0510', '    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s'),
  ].join('\n');
  const row = observeJob(run, job, input);
  assert.deepEqual(row.phases['Check workspace on MSRV'].cargo, [{ profile: 'dev', elapsed: '4.10s' }]);
  assert.deepEqual(row.phases['Test client and CLI on MSRV'].cargo, [{ profile: 'test', elapsed: '0.00s' }]);
  assert.equal(row.unassignedCargoTimings, 0);
});

test('does not guess which phase owns a shared-second completion without a run marker', () => {
  const input = at('15.052', '    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.10s');
  const row = observeJob(run, job, input);
  assert.deepEqual(row.phases['Check workspace on MSRV'].cargo, []);
  assert.deepEqual(row.phases['Test client and CLI on MSRV'].cargo, []);
  assert.equal(row.unassignedCargoTimings, 1);
});

test('flags a different cache-save outcome, not different timings', () => {
  const saved = observeJob(run, job, logs(null));
  const notSaved = observeJob(run, job, logs(null).replace(at('26.0000', `Cache saved with key: ${key}`), ''));
  assert.deepEqual(comparisonMismatches(saved, notSaved), ['Cargo cache saved']);
  assert.deepEqual(comparisonMismatches(saved, {
    ...saved,
    seconds: 45,
    cache: { ...saved.cache, seconds: 3, saveSeconds: 8 },
  }), []);
});

test('recognizes a multiline native test without assigning its completion to local-web', () => {
  const rustJob = { ...job, name: 'rust', steps: [
    step('Test Rust workspace', '05', '10'),
    step('Test native TikTok batched likes end to end', '10', '15'),
    step('Test optional local browser adapter', '15', '25'),
  ] };
  const row = observeJob(run, rustJob, [
    at('05.002', '##[group]Run bun scripts/task.ts rust-test-sharded'),
    at('05.003', '##[endgroup]'),
    at('10.033', '    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.30s'),
    at('10.100', '##[group]Run set -euo pipefail'),
    at('10.101', 'node scripts/cargo-with-linker.mjs test -p tiktools-core --locked --features native-tiktok --lib -- --list |'),
    at('10.102', '##[endgroup]'),
    at('15.011', '    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.20s'),
    at('15.020', '##[group]Run node scripts/cargo-with-linker.mjs test -p tiktools-cli --features local-web --locked'),
    at('15.023', '##[endgroup]'),
    at('15.041', '    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s'),
  ].join('\n'));
  assert.deepEqual(row.phases['Test Rust workspace'].cargo.map(({ elapsed }) => elapsed), ['4.30s']);
  assert.deepEqual(row.phases['Test native TikTok batched likes end to end'].cargo.map(({ elapsed }) => elapsed), ['4.20s']);
  assert.deepEqual(row.phases['Test optional local browser adapter'].cargo.map(({ elapsed }) => elapsed), ['0.05s']);
  assert.equal(row.unassignedCargoTimings, 0);
});
