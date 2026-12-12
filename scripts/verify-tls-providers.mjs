import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const cargoWrapper = fileURLToPath(new URL('./cargo-with-linker.mjs', import.meta.url));
const applications = ['tiktools-cli', 'tiktools-desktop'];
const modes = [
  { packageFeatures: [], provider: 'aws-lc-rs' },
  { packageFeatures: ['--no-default-features', '--features', 'tls-ring'], provider: 'ring' },
];

export function verifyProviderGraph(graph, expected) {
  const rows = graph.trim().split(/\r?\n/).map((line) => {
    const [pkg, features = ''] = line.replace(/ \(\*\)$/, '').split('|');
    return { pkg, features: features.split(',') };
  });
  const providers = new Set(['ring', 'aws-lc-rs', 'aws_lc_rs']);
  for (const name of ['tiktools-tls', 'rustls']) {
    const entries = rows.filter(({ pkg }) => pkg.startsWith(`${name} v`));
    const versions = new Set(entries.map(({ pkg }) => pkg));
    if (versions.size !== 1 || entries.some(({ features }) => !features.includes(expected)
      || features.some((feature) => providers.has(feature)
        && feature.replaceAll('_', '-') !== expected))) {
      throw new Error(`Expected exactly one ${name} version using only ${expected}: ${JSON.stringify(entries)}`);
    }
  }
  if (expected === 'ring' && rows.some(({ pkg }) => /^aws-lc-(rs|sys|fips-sys) v/.test(pkg))) {
    throw new Error('The ring production graph still includes an AWS-LC package');
  }
}

function run(command, args, timeout, capture = false) {
  const result = spawnSync(command, args, {
    cwd: root,
    encoding: 'utf8',
    env: { ...process.env, CARGO_BUILD_JOBS: '1' },
    stdio: capture ? ['ignore', 'pipe', 'inherit'] : 'inherit',
    timeout,
    maxBuffer: 8 * 1024 * 1024,
  });
  if (result.error || result.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed: ${result.error?.message ?? result.status ?? result.signal}`);
  }
  return result.stdout;
}

function main(args) {
  if (args.length > 1 || (args.length && !['--graphs-only', '--check-apps'].includes(args[0]))) {
    throw new Error('Usage: node scripts/verify-tls-providers.mjs [--graphs-only | --check-apps]');
  }
  const [mode] = args;
  console.log(`TLS verification host: ${process.platform}/${process.arch}`);

  for (const { packageFeatures, provider } of modes) {
    for (const app of applications) {
      const graph = run('cargo', [
        'tree', '--locked', '-p', app, ...packageFeatures,
        '-e', 'normal', '--prefix', 'none', '--format', '{p}|{f}',
      ], 45_000, true);
      verifyProviderGraph(graph, provider);
      console.log(`Normal graph: ${app} uses ${provider}`);
      if (mode === '--check-apps') {
        // Do not combine both applications or provider configurations in one Cargo invocation.
        run(process.execPath, [cargoWrapper, 'check', '--locked', '--bin', app === 'tiktools-cli' ? 'tiktools' : app,
          '-p', app, ...packageFeatures], 8 * 60_000);
      }
    }
    if (mode !== '--graphs-only') {
      // One process per provider: rustls installs a single process-wide default.
      run(process.execPath, [cargoWrapper, 'test', '--locked', '-p', 'tiktools-tls',
        '--no-default-features', '--features', provider, '--test', 'crypto-provider',
        '--test', 'verified-https'], 3 * 60_000);
    }
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
