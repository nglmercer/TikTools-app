import { pathToFileURL } from 'node:url';

const outputByJob = {
  docs: 'docs',
  frontend: 'frontend',
  rust: 'rust',
  msrv: 'msrv',
  'plugin-runtime': 'pluginRuntime',
  desktop: 'desktop',
};

export function requireSelectedChecks(jobs) {
  if (!jobs || typeof jobs !== 'object' || Array.isArray(jobs)) {
    throw new Error('Missing CI dependency results');
  }
  if (jobs.changes?.result !== 'success') {
    throw new Error(`changes: expected success, got ${jobs.changes?.result ?? 'missing'}`);
  }
  for (const name of Object.keys(jobs)) {
    if (name !== 'changes' && !Object.hasOwn(outputByJob, name)) {
      throw new Error(`Unexpected CI dependency: ${name}`);
    }
  }
  for (const [name, output] of Object.entries(outputByJob)) {
    const selected = jobs.changes.outputs?.[output];
    if (selected !== 'true' && selected !== 'false') {
      throw new Error(`changes: invalid selection output ${output}: ${selected ?? 'missing'}`);
    }
    const expected = selected === 'true' ? 'success' : 'skipped';
    const actual = jobs[name]?.result;
    if (actual !== expected) {
      throw new Error(`${name}: expected ${expected}, got ${actual ?? 'missing'}`);
    }
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    requireSelectedChecks(JSON.parse(process.env.RESULTS));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
