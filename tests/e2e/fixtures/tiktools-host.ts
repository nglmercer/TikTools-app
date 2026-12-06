/**
 * Reusable Playwright fake of the TikTools native host.
 *
 * Installed via `page.addInitScript()` BEFORE `page.goto()`, at the exact
 * public frontend boundary: `window.ipc.postMessage()` out,
 * `window.__webview_on_message__()` back. Behavior is data-driven through
 * the mutable `window.__TIKTOOLS_E2E_STATE__` object so specs can change
 * host responses mid-test with `page.evaluate()`.
 *
 * Unexpected RPC methods fail loudly: the dispatcher records them in
 * `state.unhandled` and answers with a JSON-RPC error, and
 * `assertNoUnhandledCalls()` fails the test at teardown.
 */

import { fileURLToPath } from 'node:url';
import type { Page } from '@playwright/test';
import { ROUTE, STORAGE_KEY } from '../../shared/index.ts';
import { installDeterministicFonts, waitForDeterministicFonts } from './deterministic-fonts.ts';
import type { VariableComparison } from '../../../src/web/features/edit-runtime-globals/model/variable-sync-adapter.ts';
import type { RuntimeVariable } from '../../../src/web/entities/runtime-global/lib/runtime-variable.ts';

declare global {
  interface Window {
    /** The fake host's mutable state, installed by `installFakeHost` before the page loads. */
    __TIKTOOLS_E2E_STATE__: E2EHostState;
  }
}

export interface E2EHostState {
  /** Methods announced through `rpc.discover`;
   * none by default, so optional Cloud areas stay hidden. */
  announcedMethods?: string[];
  /** Cloud account and v2 workspace served to the sync panel (`cloud.status`, `sync.status`, `sync.v2.*`). */
  sync?: {
    signedIn: boolean;
    enabled: boolean;
    lastSyncedAt?: number | null;
    entries: Array<Record<string, unknown>>;
    resolved: string[];
  };
  /** Cloud catalog served by `catalog.items` / `catalog.mine` / `catalog.item` (wire items). */
  catalog?: {
    items: Array<Record<string, unknown>>;
    mine?: Array<Record<string, unknown>>;
    library?: Array<Record<string, unknown>>;
    dataState?: 'ready' | 'noActiveGeneration';
    error?: {
      code: string;
      message: string;
      data?: unknown
    };
  };
  /** Runtime globals served by `globals.list` and written by `globals.set`. */
  globals?: Record<string, string>;
  typedGlobals?: Record<string, RuntimeVariable>;
  typedGlobalsRevision?: string;
  variableComparisons?: VariableComparison[];
  /** Behavior snapshot served for `automation.snapshot`. */
  automationSnapshot: Record<string, unknown>;
  automationVersions?: Record<string, string>;
  automationDelayMs?: number;
  automationRuns: Array<Record<string, unknown>>;
  pointsConfig: Record<string, unknown>;
  leaderboard: Array<Record<string, unknown>>;
  creator: Record<string, unknown> | null;
  recentCreators: Array<Record<string, unknown>>;
  gifts: Array<Record<string, unknown>>;
  processors: Array<Record<string, unknown>>;
  /** `plugins.settings.get/set` store, keyed by plugin id. */
  pluginSettings: Record<
    string,
    {
      schema: Record<string, unknown>;
      uiHints?: Record<string, unknown>;
      values: Record<string, unknown>
    }
  >;
  /** `plugins.options` store, keyed by source id. */
  pluginOptions: Record<
    string,
    {
      options: Array<{
        value: string;
        label: string
      }>;
      selected?: string | null
    }
  >;
  /** Scoped host-rendered plugin styles served by `plugins.ui.styles`, keyed by plugin id. */
  pluginUiStyles: Record<
    string,
    {
      css: string | null;
      fingerprint: string | null
    }
  >;
  /** `plugins.health` results, keyed by plugin id. */
  pluginHealth: Record<
    string,
    {
      ok: boolean;
      latencyMs: number;
      error?: string | null;
      reachable?: boolean;
      gameplayReady?: boolean
    }
  >;
  pluginTokenCandidates?: Record<
    string,
    Array<{
      id: string;
      label: string
    }>
  >;
  pluginSetupEndpoints?: Record<string, string>;
  pluginSetupHealth?: E2EHostState['pluginHealth'];
  /** `plugins.action.execute` results, keyed by action type. */
  actionOutcomes: Record<
    string,
    {
      ok: boolean;
      summary: string;
      logs?: string[];
      error?: string | null
    }
  >;
  /** `app.state.*` key/value store. */
  appState: Record<string, string>;
  /** Authoritative `live.status`/`live.connect`/`live.disconnect` result. */
  liveStatus: {
    connected: boolean;
    uniqueId: string | null;
    roomId: string | null;
    connectionId: string | null;
    native: boolean;
  };
  /** Page served for `live.channels` (read-only LIVE browse). */
  liveMonitor?: Record<string, unknown>;
  feedJournal?: Array<{
    cursor: number;
    event: Record<string, unknown>
  }>;
  liveChannels: {
    rooms: Array<Record<string, unknown>>;
    nextOffset?: number
  };
  /** Methods forced to fail: method -> message, or `{ code, message }` to
   *  exercise a specific JSON-RPC error code. */
  failures: Record<string, string | {
    code: string;
    message: string
  }>;
  /** Artificial delay (ms) for `plugins.action.execute` responses. */
  actionDelayMs: number;
  /** Every RPC call received, in order. */
  calls: Array<{
    method: string;
    params: Record<string, unknown>;
    meta?: Record<string, unknown>
  }>;
  /** Calls with no fake handler — must stay empty. */
  unhandled: string[];
  /** Legacy `type:` messages (plugin-ui-open/close), in order. */
  legacyMessages: Array<Record<string, unknown>>;
  frontendReady: boolean;
}

export function baseHostState(overrides: Partial<E2EHostState> = {}): E2EHostState {
  return {
    automationSnapshot: {
      actions: [],
      events: [],
      plugins: [],
      actionTypes: [],
      eventTypes: [],
      pluginTemplates: [],
      pluginPages: [],
      translations: {},
    },
    automationRuns: [],
    pointsConfig: {
      currencyName: 'Points',
      pointsPerCoin: 1.0,
      pointsPerCoinEnabled: true,
      pointsPerShare: 3.0,
      pointsPerShareEnabled: true,
      pointsPerChat: 1.0,
      pointsPerChatEnabled: true,
      pointsPerLike: 0.1,
      pointsPerLikeEnabled: true,
      pointsPerFollow: 5.0,
      pointsPerFollowEnabled: true,
      pointsPerJoin: 0.5,
      pointsPerJoinEnabled: false,
      subBonusMultiplier: 0.0,
      pointsPerLevel: 100,
    },
    leaderboard: [],
    creator: null,
    recentCreators: [],
    gifts: [],
    processors: [],
    pluginSettings: {},
    pluginOptions: {},
    pluginUiStyles: {},
    pluginHealth: {},
    actionOutcomes: {},
    appState: {},
    liveStatus: {
      connected: false,
      uniqueId: null,
      roomId: null,
      connectionId: null,
      native: true,
    },
    liveChannels: { rooms: [] },
    failures: {},
    actionDelayMs: 0,
    calls: [],
    unhandled: [],
    legacyMessages: [],
    frontendReady: false,
    ...overrides,
  };
}

const INIT_SCRIPT_PATH = fileURLToPath(new URL('./host-init.js', import.meta.url));

export interface ConsoleCapture {
  errors: string[];
  assertClean(): void;
}

/** Installs the fake host and returns console/pageerror capture. */
export async function installFakeHost(
  page: Page,
  state: E2EHostState,
  options: {
    locale?: string;
    theme?: string
  } = {},
): Promise<ConsoleCapture> {
  const errors: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => {
    errors.push(error instanceof Error ? error.message : String(error));
  });
  await installDeterministicFonts(page);
  await page.addInitScript(
    ({ initial, locale, theme, localeKey }) => {
      window.__TIKTOOLS_E2E_STATE__ = initial;
      try {
        if (locale) localStorage.setItem(localeKey, locale);
        if (theme) localStorage.setItem('tiktok-live-theme', theme);
      } catch {
        // Storage may be unavailable; the app tolerates that.
      }
    },
    { initial: state, locale: options.locale, theme: options.theme, localeKey: STORAGE_KEY.locale },
  );
  await page.addInitScript({ path: INIT_SCRIPT_PATH });
  return {
    errors,
    assertClean(): void {
      if (errors.length > 0) {
        throw new Error(`Unexpected browser console/page errors:\n${errors.join('\n')}`);
      }
    },
  };
}

/** Reads the current fake-host state from the page. */
/** Legacy shell messages of one type;
 * the shell also posts housekeeping messages the page tests ignore. */
export async function legacyMessagesOf(page: Page, type: string): Promise<Array<Record<string, unknown>>> {
  return (await readHostState(page)).legacyMessages.filter((message) => message.type === type);
}

export async function readHostState(page: Page): Promise<E2EHostState> {
  return page.evaluate(() => window.__TIKTOOLS_E2E_STATE__);
}

/**
 * Writes back fake-host state mutated in Node (drivers mid-test changes).
 * Read with `readHostState`, mutate the plain object, write it back —
 * no code crosses the boundary, only JSON-serializable data. The write
 * mutates the live object in place (preserving `calls`/`unhandled` array
 * identity) because the dispatcher closes over them.
 */
export async function writeHostState(page: Page, state: E2EHostState): Promise<void> {
  await page.evaluate((next) => {
    const current = window.__TIKTOOLS_E2E_STATE__;
    const { calls, unhandled, ...rest } = next;
    Object.assign(current, rest);
    current.calls.length = 0;
    current.calls.push(...calls);
    current.unhandled.length = 0;
    current.unhandled.push(...unhandled);
  }, state);
}

/** Fails when the app called RPC methods the fake host does not implement. */
export async function assertNoUnhandledCalls(page: Page): Promise<void> {
  const state = await readHostState(page);
  if (state.unhandled.length > 0) {
    throw new Error(`Unhandled TikTools RPC calls in Playwright host: ${state.unhandled.join(', ')}`);
  }
}

/** Counts calls to one RPC method (persistence coalescing assertions). */
export async function countCalls(page: Page, method: string): Promise<number> {
  const state = await readHostState(page);
  return state.calls.filter((call) => call.method === method).length;
}

/** Emits a domain-event topic notification as if the host pushed it. */
export async function emitTopic(page: Page, topic: string, data: unknown = {}): Promise<void> {
  await page.evaluate(
    ({ topic, data }) => {
      window.__webview_on_message__?.(JSON.stringify({ method: 'event', params: { topic, data } }));
    },
    { topic, data },
  );
}

/** Emits a legacy host push message as if the host sent it. */
export async function emitPush(page: Page, message: Record<string, unknown>): Promise<void> {
  await page.evaluate((message) => {
    window.__webview_on_message__?.(JSON.stringify(message));
  }, message);
}

/** Lazy route modules can finish mounting after the document load event. */
export async function waitForFrontend(page: Page): Promise<void> {
  await page.waitForFunction(() => window.__TIKTOOLS_E2E_STATE__.frontendReady);
}

/** Opens the app at a route and waits until the frontend reports ready. */
export async function openApp(page: Page, route: string = ROUTE.root): Promise<void> {
  await page.goto(route);
  await waitForFrontend(page);
  await waitForDeterministicFonts(page);
}
