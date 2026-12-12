// Read already-downloaded Actions logs. Never starts jobs or compiles code.
import { closeSync, constants, fstatSync, openSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const LANES = {
  rust: [
    'Run Rust Clippy', 'Test Rust workspace', 'Test native TikTok batched likes end to end',
    'Test optional local browser adapter', 'Verify control surface end to end',
  ],
  msrv: ['Check workspace on MSRV', 'Test client and CLI on MSRV'],
};
const MAX_SAMPLES = 12;
const MAX_SNAPSHOT_BYTES = 16 * 1024 * 1024;
const CACHE_ACTION = /^(Cache|Restore) Cargo dependencies and build output$/;

function details(text) {
  return text.replaceAll(/\u001b\[[0-?]*[ -/]*[@-~]/g, '').replace(/^\uFEFF/, '').split(/\r?\n/)
    .map((line) => {
      const row = /^(\d{4}-\d\d-\d\dT\S+Z) (.*)$/.exec(line);
      return row ? { time: Date.parse(row[1]), text: row[2].trim() } : { time: NaN, text: line.trim() };
    });
}

function seconds(start, end) {
  if (!start || !end) return null;
  const elapsed = (Date.parse(end) - Date.parse(start)) / 1000;
  return Number.isFinite(elapsed) && elapsed >= 0 ? elapsed : null;
}

function cacheObservation(rows, lane) {
  const prefix = `cargo-v3-${lane}-`;
  const start = rows.findIndex(({ text }) => text.startsWith(`key: ${prefix}`));
  const action = start < 0 ? [] : rows.slice(start);
  const key = action[0]?.text.slice(5) ?? null;
  const restored = action.findIndex(({ text }) => text.startsWith(`Cache restored from key: ${prefix}`));
  const restoredKey = restored < 0 ? null : action[restored].text.slice('Cache restored from key: '.length);
  const miss = action.some(({ text }) => text.startsWith(`Cache not found for input keys: ${prefix}`));
  const state = restoredKey && key ? (restoredKey === key ? 'exact' : 'fallback') : miss ? 'miss' : 'unknown';
  const [, bytes] = restored < 0 ? [] : (action.slice(0, restored).reverse()
    .map(({ text }) => /^Cache Size: .*\((\d+) B\)$/.exec(text)).find(Boolean) ?? []);
  return { state, key, restoredKey, bytes: bytes ? Number(bytes) : null };
}

export function observeJob(run, job, log) {
  if (!Object.hasOwn(LANES, job.name)) throw new Error(`Unsupported lane: ${job.name}`);
  const rows = details(log);
  // API intervals are whole seconds; keep the final fractional second so
  // cache and Cargo completion messages at that boundary are not lost.
  const stepRows = (step) => rows.filter(({ time }) => time >= Date.parse(step.started_at) && time < Date.parse(step.completed_at) + 1000);
  const cacheStep = job.steps.find((step) => CACHE_ACTION.test(step.name) && step.conclusion === 'success');
  const cache = cacheObservation(cacheStep ? stepRows(cacheStep) : [], job.name);
  const saveStep = job.steps.find((step) => /^Post Cache Cargo dependencies and build output$/.test(step.name));
  const saved = rows.some(({ text }) => text.startsWith(`Cache saved with key: cargo-v3-${job.name}-`));
  const imageRow = rows.findIndex(({ text }) => text.startsWith('Image: '));
  const image = imageRow < 0 ? null : [rows[imageRow].text.slice(7), rows[imageRow + 1]?.text.match(/^Version: (\S+)$/)?.[1] ?? null];
  const phases = Object.fromEntries(LANES[job.name].map((name) => {
    const step = job.steps.find((step) => step.name === name);
    if (!step) return [name, null];
    const cargo = stepRows(step).map(({ text }) => /^Finished `([^\x60]+)` profile .* target\(s\) in (.+)$/.exec(text))
      .filter(Boolean).map(([, profile, elapsed]) => ({ profile, elapsed }));
    return [name, { conclusion: step.conclusion, seconds: seconds(step.started_at, step.completed_at), cargo }];
  }));
  return {
    id: job.id, run: run.id, sha: run.head_sha, event: run.event, lane: job.name, conclusion: job.conclusion,
    attempt: job.run_attempt ?? null, snapshotAttempt: run.run_attempt ?? null,
    image, seconds: seconds(job.started_at, job.completed_at),
    cache: {
      ...cache, action: cacheStep?.name ?? null,
      seconds: seconds(cacheStep?.started_at, cacheStep?.completed_at),
      saved, saveSeconds: saved ? seconds(saveStep?.started_at, saveStep?.completed_at) : null,
    },
    phases,
  };
}

export function comparisonMismatches(a, b) {
  const result = [];
  if (a.conclusion !== 'success' || b.conclusion !== 'success') result.push('non-successful job');
  if ([a, b].some(({ attempt, snapshotAttempt }) => attempt !== null && snapshotAttempt !== null
    && attempt !== snapshotAttempt)) result.push('job from a different attempt than its run snapshot');
  if (a.seconds === null || b.seconds === null) result.push('missing runner duration');
  for (const field of ['lane', 'event']) if (a[field] !== b[field]) result.push(field);
  if (!a.image?.[1] || !b.image?.[1] || a.image.join('/') !== b.image.join('/')) result.push('runner image/version');
  for (const field of ['state', 'key', 'restoredKey', 'bytes', 'action']) {
    if (a.cache[field] !== b.cache[field]) result.push(`Cargo cache ${field}`);
  }
  if (!a.cache.key || !b.cache.key || a.cache.seconds === null || b.cache.seconds === null
    || a.cache.state === 'unknown' || b.cache.state === 'unknown'
    || [a, b].some(({ cache }) => cache.state !== 'miss' && !cache.bytes)) result.push('incomplete Cargo cache evidence');
  for (const name of new Set([...Object.keys(a.phases), ...Object.keys(b.phases)])) {
    const left = a.phases[name];
    const right = b.phases[name];
    if (left?.conclusion !== 'success' || right?.conclusion !== 'success') result.push(`missing/suspended phase: ${name}`);
    else if (left.seconds === null || right.seconds === null) result.push(`missing phase duration: ${name}`);
  }
  return result;
}

function read(dir, name) {
  const fd = openSync(join(dir, name), constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    const stat = fstatSync(fd);
    if (!stat.isFile() || stat.size > MAX_SNAPSHOT_BYTES) {
      throw new Error(`Not a regular snapshot under ${MAX_SNAPSHOT_BYTES} bytes: ${name}`);
    }
    return readFileSync(fd, 'utf8');
  } finally {
    closeSync(fd);
  }
}

function cli([dir, lane, baseline, ...candidates]) {
  if (!dir || !Object.hasOwn(LANES, lane) || !baseline || !candidates.length || candidates.length >= MAX_SAMPLES
    || ![baseline, ...candidates].every((id) => /^\d+$/.test(id))) {
    throw new Error('Usage: node docs/internal/forge/observe-ci.mjs SNAPSHOT_DIR rust|msrv BASELINE_RUN CANDIDATE_RUN... (12 runs maximum)');
  }
  const observations = [baseline, ...candidates].map((runId) => {
    const run = JSON.parse(read(dir, `run-${runId}.json`));
    const jobs = JSON.parse(read(dir, `jobs-${runId}.json`)).jobs.filter((job) => job.name === lane);
    const job = jobs.find((job) => job.run_attempt === run.run_attempt) ?? (jobs.length === 1 ? jobs[0] : null);
    if (!job) throw new Error(`Run ${runId} has no unambiguous ${lane} job in this snapshot`);
    return observeJob(run, job, read(dir, `job-${job.id}.log`));
  });
  console.log(JSON.stringify({
    observations,
    candidateVsBaseline: observations.slice(1).map((candidate) => ({
      run: candidate.run, mismatches: comparisonMismatches(observations[0], candidate),
    })),
  }, null, 2));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try { cli(process.argv.slice(2)); }
  catch (error) { console.error(error.message); process.exitCode = 1; }
}
