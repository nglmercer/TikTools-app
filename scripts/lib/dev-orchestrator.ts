import { prepareDevelopmentPlugins } from '../dev-plugins.ts';
import {
  DEV_HOST_STOP_TIMEOUT_MS,
  findDesktopOwners,
  isControlHostRunning,
  waitForControlHostToStop,
} from './dev-launch.ts';

/** Resolve or stage the development plugin root unless explicitly disabled. */
export async function developmentPluginRoot(): Promise<string | undefined> {
  if (process.env.TIKTOOLS_DEV_PLUGINS_DIR) return process.env.TIKTOOLS_DEV_PLUGINS_DIR;
  if (process.env.TIKTOOLS_SKIP_DEV_PLUGINS === '1') return undefined;
  return prepareDevelopmentPlugins();
}

/** Wait for a previous control host, optionally also refusing desktop processes. */
export async function ensureNoStaleHost(options: { includeDesktopOwners?: boolean } = {}): Promise<void> {
  const probe = options.includeDesktopOwners
    ? async () => (await isControlHostRunning()) || findDesktopOwners().length > 0
    : isControlHostRunning;
  if (await probe()) {
    console.log(`A TikTools desktop/control host is still stopping; waiting up to ${DEV_HOST_STOP_TIMEOUT_MS / 1000}s...`);
    if (!await waitForControlHostToStop(DEV_HOST_STOP_TIMEOUT_MS, probe)) {
      throw new Error('a TikTools desktop/control host is still running after the shutdown wait');
    }
  }
  if (options.includeDesktopOwners) {
    const owners = findDesktopOwners();
    if (owners.length > 0) throw new Error(`a TikTools desktop is already running (PID ${owners.join(', ')})`);
  }
}

export type OwnedChild = ReturnType<typeof Bun.spawn>;

export function spawnOwned(cmd: string[], options: { cwd: string; env?: NodeJS.ProcessEnv }): OwnedChild {
  return Bun.spawn({
    cmd,
    cwd: options.cwd,
    env: options.env ?? process.env,
    stdin: 'inherit',
    stdout: 'inherit',
    stderr: 'inherit',
  });
}

export function terminateChildren(children: readonly OwnedChild[]): void {
  for (const child of children) {
    try {
      child.kill();
    } catch {
      // Already exited; nothing to stop.
    }
  }
}

export async function runInherited(cmd: string[], options: { cwd: string; env?: NodeJS.ProcessEnv }): Promise<void> {
  const child = spawnOwned(cmd, options);
  const code = await child.exited;
  if (code !== 0) throw new Error(`${cmd.join(' ')} exited with code ${code}`);
}
