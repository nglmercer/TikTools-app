#!/usr/bin/env bun
/**
 * Opt-in process-tree RSS sampler (Bun port of the retired
 * `scripts/profile-live-memory.py`; the Windows-only wrapper
 * `profile-live-memory-windows.py` is consolidated into this file).
 * No third-party Python packages are required: Linux reads /proc
 * directly and Windows samples through the built-in CIM cmdlets.
 * RSS sums include shared pages; they are not private/unique memory.
 * Never reads process arguments or environment variables.
 */

import { enumOption, integerOption, parseCliArgs } from './lib/cli-args.ts';
import {
  CSV_HEADER,
  IS_WINDOWS,
  MEMORY_KIND,
  belongsToParentDefault,
  descendants,
  hostActivityDefault,
  treeActivity,
  processIdentityDefault,
  processSampleDefault,
  windowsProcessesDefault,
  windowsSnapshot,
  type ProcInfo,
  type ProcessSample,
} from './lib/process-memory.ts';

export {
  CSV_HEADER,
  IS_WINDOWS,
  MEMORY_KIND,
  belongsToParentDefault,
  cpuTicks,
  descendants,
  hostActivityDefault,
  processIdentityDefault,
  processSampleDefault,
  sha256Hex,
  treeActivity,
  windowsProcessesDefault,
  windowsSnapshot,
} from './lib/process-memory.ts';
export type { ProcInfo, ProcessSample } from './lib/process-memory.ts';

export function healthDefault(cli: string): { counts: Record<string, unknown>; state: string } {
  try {
    const result = Bun.spawnSync({
      cmd: [cli, 'rpc', 'system.health', '{}'],
      stdout: 'pipe',
      stderr: 'ignore',
      timeout: 5000,
    });
    if (!result.success) return { counts: {}, state: 'unavailable' };
    const value: unknown = JSON.parse(result.stdout.toString());
    const counts =
      value && typeof value === 'object' && !Array.isArray(value)
        ? ((value as Record<string, unknown>)['result'] ?? value)
        : null;
    if (counts && typeof counts === 'object' && !Array.isArray(counts)) {
      return { counts: counts as Record<string, unknown>, state: 'ok' };
    }
    return { counts: {}, state: 'unavailable' };
  } catch {
    return { counts: {}, state: 'unavailable' };
  }
}

export type SampleOptions = {
  pid: number;
  cli: string;
  samples: number;
  interval: number;
  label: string;
  commit: string;
  phase: 'idle' | 'load' | 'cleanup';
};

export type SamplingDeps = {
  processIdentity?: (pid: number) => string | null;
  health?: (cli: string) => { counts: Record<string, unknown>; state: string };
  windowsProcesses?: () => Record<number, ProcInfo>;
  sample?: (pid: number) => ProcessSample;
  belongs?: (child: number, parent: number) => boolean;
  hostActivity?: (pid: number) => [number | null, number | null];
  clockTicks?: () => number;
  now?: () => number;
  sleep?: (ms: number) => Promise<void>;
  write?: (line: string) => void;
};

function record(value: unknown): Record<string, unknown> {
  return value && typeof value === 'object' && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

function cell(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'boolean') return value ? 'True' : 'False';
  const text = String(value);
  return text.includes(',') || text.includes('"') || text.includes('\n') || text.includes('\r')
    ? `"${text.replaceAll('"', '""')}"`
    : text;
}

export function csvLine(values: unknown[]): string {
  return values.map(cell).join(',');
}

function clockTicksDefault(): number {
  if (IS_WINDOWS) return 1;
  try {
    const result = Bun.spawnSync({ cmd: ['getconf', 'CLK_TCK'], stdout: 'pipe', stderr: 'ignore' });
    const parsed = Number(result.stdout.toString().trim());
    return Number.isFinite(parsed) && parsed > 0 ? parsed : 100;
  } catch {
    return 100;
  }
}

export async function runSampling(options: SampleOptions, deps: SamplingDeps = {}): Promise<void> {
  const processIdentity = deps.processIdentity ?? processIdentityDefault;
  const health = deps.health ?? healthDefault;
  const windowsProcesses = deps.windowsProcesses ?? windowsProcessesDefault;
  const sample = deps.sample ?? processSampleDefault;
  const belongs = deps.belongs ?? belongsToParentDefault;
  const hostActivity = deps.hostActivity ?? hostActivityDefault;
  const clockTicks = (deps.clockTicks ?? clockTicksDefault)();
  const now = deps.now ?? (() => performance.now() / 1000);
  const sleep = deps.sleep ?? ((ms: number) => Bun.sleep(ms));
  const write = deps.write ?? ((line: string) => console.log(line));

  const { pid, cli, samples, interval, label, commit, phase } = options;
  const identity = processIdentity(pid);
  const began = now();
  write(csvLine(CSV_HEADER));
  let previousTicks: number | null = null;
  let previousAt: number | null = null;
  for (let index = 0; index < samples; index += 1) {
    let { counts, state } = health(cli);
    if (counts['pid'] !== undefined && counts['pid'] !== pid) {
      counts = {};
      state = 'pid_mismatch';
    }
    const at = now();
    const sameHost = identity !== null && identity !== undefined && processIdentity(pid) === identity;
    if (!sameHost) {
      counts = {};
      state = 'host_exited_or_reused';
    }
    let rss: [number | null, number, number, number, boolean];
    let activity: [number, number, number];
    let threads: number | null;
    let ticks: number | null;
    if (IS_WINDOWS) {
      const { tree, truncated } = sameHost ? windowsSnapshot(pid, windowsProcesses()) : { tree: {}, truncated: false };
      let host: ProcInfo | null = tree[pid] ?? null;
      if (host && host.created !== identity) {
        for (const key of Object.keys(tree)) delete tree[Number(key)];
        host = null;
        counts = {};
        state = 'host_exited_or_reused';
      }
      threads = host ? host.threads : null;
      ticks = host ? host.cpu : null;
      const lanes: [number | null, number, number, number, boolean] = [host ? host.rss : null, 0, 0, 0, truncated];
      for (const [childText, info] of Object.entries(tree)) {
        if (Number(childText) === pid) continue;
        const lane =
          info.name.includes('webview') || info.name.includes('webkit')
            ? 2
            : info.name.includes('plugin')
              ? 1
              : 3;
        (lanes[lane] as number) += info.rss;
      }
      rss = lanes;
      activity = [
        Object.keys(tree).length,
        Object.values(tree).filter((info) => info.name.includes('webview') || info.name.includes('webkit')).length,
        Object.values(tree).reduce((total, info) => total + info.threads, 0),
      ];
    } else {
      [threads, ticks] = sameHost ? hostActivity(pid) : [null, null];
      rss = sameHost ? descendants(pid, sample, belongs) : [null, 0, 0, 0, false];
      activity = sameHost ? treeActivity(pid, sample, belongs, hostActivity) : [0, 0, 0];
    }
    let cpu: number | null = null;
    if (ticks !== null && previousTicks !== null && previousAt !== null && ticks >= previousTicks) {
      cpu = Math.round((100 * (ticks - previousTicks) * 1000) / clockTicks / ((at - previousAt) * 1000)) / 1000;
    }
    previousTicks = ticks;
    previousAt = at;
    const connection = record(counts['liveConnection']);
    const analytics = record(counts['analytics']);
    const plugins = record(counts['plugins']);
    const points = record(counts['points']);
    const ingress = record(counts['liveIngress']);
    const dedup = record(counts['liveDedup']);
    const automation = record(counts['automation']);
    const processors = record(counts['processorStats']);
    const memory = record(counts['memory']);
    const desktop = counts['desktop'];
    const treeSum = rss[0] === null || rss[0] === undefined ? null : (rss[0] as number) + rss[1] + rss[2] + rss[3];
    write(
      csvLine([
        index,
        ...rss,
        state,
        analytics['pending'],
        analytics['failures'],
        analytics['overload'],
        plugins['eventWorkers'],
        plugins['outstandingCalls'],
        plugins['droppedEvents'],
        counts['automationActiveTasks'],
        points['hotSize'],
        points['hotCapacity'],
        points['writerQueued'],
        points['writeErrors'],
        points['writerOverload'],
        ingress['queued'],
        ingress['accepted'],
        ingress['droppedData'],
        ingress['droppedCritical'],
        ingress['broadcastLagged'],
        dedup['duplicates'],
        automation['admitted'],
        automation['rejected'],
        automation['actionsFailed'],
        processors['overloaded'],
        memory['hostRssBytes'],
        label,
        phase,
        Math.round((at - began) * 1000) / 1000,
        threads,
        cpu,
        connection['generation'],
        connection['state'],
        commit,
        pid,
        treeSum,
        ...activity,
        MEMORY_KIND,
        desktop === undefined || desktop === null ? '' : JSON.stringify(desktop),
      ]),
    );
    if (index + 1 < samples) await sleep(interval * 1000);
  }
}

export function parseArgs(argv: string[]): SampleOptions {
  const fail = (message: string): never => {
    console.error(`profile-live-memory: ${message}`);
    process.exit(2);
  };
  if (argv.includes('--help') || argv.includes('-h')) {
    console.log(
      'Opt-in process-tree RSS sampler. RSS sums include shared pages; they are not private/unique memory.\n' +
        'Options: --pid <PID> (required) [--cli <path>] [--samples N] [--interval S]\n' +
        '         [--label <text>] [--commit <sha>] [--phase idle|load|cleanup]',
    );
    process.exit(0);
  }
  let parsed = parseCliArgs([], { values: [] });
  try {
    parsed = parseCliArgs(argv, {
      values: ['--pid', '--cli', '--samples', '--interval', '--label', '--commit', '--phase'],
      flags: ['--help', '-h'],
    });
  } catch (error) {
    fail(error instanceof Error ? error.message : String(error));
  }
  let pid = 0;
  let samples = 120;
  let phase: SampleOptions['phase'] = 'load';
  try {
    pid = integerOption(parsed, '--pid', 0, { min: 1, max: Number.MAX_SAFE_INTEGER });
    samples = integerOption(parsed, '--samples', 120, { min: 1, max: 3600 });
    phase = enumOption(parsed, '--phase', 'load', ['idle', 'load', 'cleanup'] as const);
  } catch (error) {
    fail(error instanceof Error ? error.message : String(error));
  }
  const interval = Number(parsed.values.get('--interval') ?? '1.0');
  const label = parsed.values.get('--label') ?? 'unlabelled';
  const commit = parsed.values.get('--commit') ?? 'unknown';
  if (!Number.isFinite(interval) || interval < 0.1 || interval > 60) fail('use a 0.1..60 second interval');
  if (label.length > 64 || [...label].some((char) => char < ' ')) {
    fail('label must be at most 64 printable characters');
  }
  return { pid, cli: parsed.values.get('--cli') ?? 'target/debug/tiktools', samples, interval, label, commit, phase };
}

if (import.meta.main) {
  await runSampling(parseArgs(process.argv.slice(2)));
}
