// Sign a TikTools instance in to the local backend without a browser.
// Works for the desktop app (its default control IPC) and for a headless host.
//
//   bun scripts/e2e/login-instance.ts --target desktop [--email E --password P]
//   bun scripts/e2e/login-instance.ts --target headless --name N --home H [--start-host] [--email E --password P]
//
// Without --email/--password a new temporary account is created on the backend.
// Env: TT_BIN (CLI), TT_CLOUD_ORIGIN (default http://127.0.0.1:3000), TT_DEV_PLUGINS (default .dev-plugins)
import { spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { completeCloudHandoff, signInAccount, signUpAccount, temporaryCredentials } from '../lib/cloud-e2e.ts';

const root = resolve(import.meta.dir, '..', '..');
const exe = process.platform === 'win32' ? 'tiktools.exe' : 'tiktools';
const bin = process.env.TT_BIN ?? join(root, 'target', 'debug', exe);
const origin = process.env.TT_CLOUD_ORIGIN ?? 'http://127.0.0.1:3000';
const pluginsDir = process.env.TT_DEV_PLUGINS ?? join(root, '.dev-plugins');

const args = process.argv.slice(2);
const flag = (name: string) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : undefined;
};
const target = flag('--target') ?? 'desktop';
const name = flag('--name');
const home = flag('--home');

function fail(message: string): never {
  console.error(`FAIL: ${message}`);
  process.exit(1);
}

// desktop: no overrides, so the CLI uses the app's default IPC and home.
// headless: the IPC name and home must match the host's.
function envFor(): NodeJS.ProcessEnv {
  if (target === 'desktop') {
    const copy = { ...process.env };
    delete copy.TIKTOOLS_IPC_NAME;
    delete copy.TIKTOOLS_HOME;
    return copy;
  }
  if (!name || !home) fail('headless needs --name and --home');
  return { ...process.env, TIKTOOLS_IPC_NAME: name, TIKTOOLS_HOME: home };
}

function cli(cliArgs: string[]): Promise<{ code: number; out: string; err: string }> {
  return new Promise((done) => {
    const child = spawn(bin, cliArgs, { env: envFor() });
    let out = '';
    let err = '';
    child.stdout.on('data', (chunk) => (out += chunk));
    child.stderr.on('data', (chunk) => (err += chunk));
    child.on('close', (code) => done({ code: code ?? 1, out, err }));
  });
}

// The CLI prints arbitrary JSON; the e2e script reads it directly.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
async function cliJson(cliArgs: string[]): Promise<any> {
  const result = await cli(cliArgs);
  if (result.code !== 0) fail(`tiktools ${cliArgs.join(' ')}: ${result.err || result.out}`);
  return JSON.parse(result.out);
}

async function ensureAccount(): Promise<{ email: string; password: string; generated: boolean }> {
  const existing = flag('--email');
  const generated = temporaryCredentials();
  const credentials = existing
    ? { email: existing, password: flag('--password') ?? generated.password, generated: false }
    : { ...generated, generated: true };
  if (!existing) await signUpAccount(origin, credentials).catch((error) => fail(error instanceof Error ? error.message : String(error)));
  return credentials;
}

async function startHeadless(): Promise<void> {
  if (!name || !home) fail('--start-host needs --name and --home');
  mkdirSync(home, { recursive: true });
  const child = spawn(bin, ['host', '--ipc'], {
    env: { ...envFor(), TIKTOOLS_CLOUD_ORIGIN: origin, TIKTOOLS_DEV_PLUGINS_DIR: pluginsDir },
    detached: true,
    stdio: 'ignore',
  });
  child.unref();
  for (let i = 0; i < 80; i++) {
    if ((await cli(['system', 'info'])).code === 0) return;
    await Bun.sleep(250);
  }
  fail('the headless host did not start');
}

async function login(email: string, password: string): Promise<void> {
  const cookie = await signInAccount(origin, { email, password }).catch((error) => fail(error instanceof Error ? error.message : String(error)));
  const begun = await cliJson(['api', 'call', 'cloud.login.begin']);
  await completeCloudHandoff({
    origin,
    cookie,
    browserUrl: begun.browserUrl,
    completeLogin: () => cli(['api', 'call', 'cloud.login.complete']),
  }).catch((error) => fail(error instanceof Error ? error.message : String(error)));
}

const { email, password, generated } = await ensureAccount();
if (target === 'headless' && args.includes('--start-host')) await startHeadless();
await login(email, password);
const status = await cliJson(['api', 'call', 'cloud.status']);
if (status.state !== 'signed-in') fail(`${target} is not signed in: ${JSON.stringify(status)}`);
console.log(`${target}: signed-in as ${status.email} (accountId ${status.accountId})`);
console.log(`ACCOUNT ${email}`);
// codeql[js/clear-text-logging] Disposable credentials created by this E2E helper are intentionally printed for operator reuse; user-supplied passwords are never printed.
if (generated) console.log(`PASSWORD ${password}`);
