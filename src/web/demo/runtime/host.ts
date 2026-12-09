import type { BehaviorRun, LiveAction, LiveEvent } from '../../../automation/behavior/types.ts';
import type { AutomationEvent } from '../../../automation/types.ts';
import { matchesAllFilters } from '../../../automation/behavior/filter-simulation.ts';
import { renderTemplate } from '../../../automation/behavior/templates.ts';
import { GENERIC_TRIGGER_ALIASES } from '@/entities/automation/lib/automation-records.ts';
import type { AnalyticsTotals, UiEvent } from '../../../shared/messages.ts';
import type { RequestMetadata, ResourceVersion } from '@/shared/api/control-contracts.ts';
import type { RuntimeVariable } from '@/entities/runtime-global/lib/runtime-variable.ts';
import { isRuntimeVariable, variableText } from '@/entities/runtime-global/lib/runtime-variable.ts';
import type { ScenarioId, DemoLocale } from '../scenarios.ts';
import { scenarioState, DEMO_AT } from '../fixtures/scenario-state.ts';
import { demoActivity } from '../fixtures/audience.ts';
import { createDemoTransport, demoMethod, DemoRpcError, objectParams, stringParam, type DemoMethod } from './transport.ts';
import { openLiveRelay, LIVE_RELAY_API_URL, type LiveRelaySession } from './live-relay.ts';
import { fetchLiveDiscoveryPage } from './live-discovery.ts';
// Type-only: the vendored decoder itself is lazy-loaded by live-relay.ts and
// never becomes part of the deterministic demo bundle.
import type { LiveEvent as RelayLiveEvent } from '../vendor/tiktok-live/types.ts';
import { demoLimits, demoTiming } from '../contract.ts';
import type { ConnectionCase } from '../frame-messages.ts';

const clone = <T>(value: T): T => structuredClone(value);
const bounded = (value: unknown, name: string, max = 512) => stringParam(value, name, max);
const fail = (message: string): never => { throw new DemoRpcError('demo_unsupported', message); };
const safeNumber = (value: unknown, fallback = 0) => typeof value === 'number' && Number.isFinite(value) ? Math.max(-10000, Math.min(10000, value)) : fallback;
const isObject = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === 'object' && !Array.isArray(value);
const automationTriggerMatches = (ruleTrigger: string, eventType: string): boolean => ruleTrigger === eventType || GENERIC_TRIGGER_ALIASES[eventType] === ruleTrigger;
const isLiveAction = (value: unknown): value is LiveAction =>
  isObject(value) && (value.schemaVersion === 1 || value.schemaVersion === 2) && typeof value.id === 'string' &&
  typeof value.name === 'string' && typeof value.typeId === 'string' && typeof value.enabled === 'boolean' && isObject(value.config);
const isLiveEvent = (value: unknown): value is LiveEvent =>
  isObject(value) && value.schemaVersion === 1 && typeof value.id === 'string' && typeof value.name === 'string' &&
  typeof value.enabled === 'boolean' && typeof value.trigger === 'string' && Array.isArray(value.filters) &&
  typeof value.cooldownMs === 'number' && (value.cooldownScope === 'global' || value.cooldownScope === 'user') &&
  Array.isArray(value.actionIds) && value.actionIds.every((id) => typeof id === 'string') && (value.runMode === 'all' || value.runMode === 'random');
const asLiveRecord = (record: unknown, kind: 'action' | 'event'): LiveAction | LiveEvent => {
  if (isObject(record)) {
    if (kind === 'action') {
      if (isLiveAction(record)) return record;
    } else if (isLiveEvent(record)) return record;
  }
  throw new DemoRpcError('invalid_params', 'Invalid automation record.');
};

/** Deliberately explicit host: supported methods mutate bounded memory, never execute external effects. */
export interface DemoHostOptions { liveRelay?: boolean }

export function createDemoHost(scenario: ScenarioId, locale: DemoLocale = 'en', options: DemoHostOptions = {}) {
  const { state, snapshot } = scenarioState(scenario);
  const methods: Record<string, DemoMethod> = {};
  const versions = new Map<string, string>();
  const committed = new Set<string>();
  const cooldowns = new Map<string, number>();
  let ticks = 0;
  let paused = true;
  let disposed = false;
  let signedIn = true;
  let logError = false;
  let connectionExample: { kind: ConnectionCase; message: string } = { kind: 'normal', message: '' };
  let runSequence = 0;
  let overlaySequence = 1;
  const sum = (key: string) => state.leaderboard.reduce((total, viewer) => total + safeNumber(viewer[key]), 0);
  const totals: AnalyticsTotals = { chats: sum('totalChats'), giftEvents: state.leaderboard.length, gifts: sum('totalCoins'), diamonds: sum('totalCoins'), likeEvents: state.leaderboard.length, likes: sum('totalLikes'), joins: state.leaderboard.length, follows: 2, shares: sum('totalShares'), peakViewers: state.leaderboard.length };
  const sessionLikes = new Map<string, number>();
  const board = () => [...state.leaderboard].sort((left, right) => Number(right.points) - Number(left.points));
  const overlayId = '00000000-0000-4000-8000-000000000001';
  const overlays = new Map<string, { id: string; revision: number; status: string; document: Record<string, unknown> }>([[overlayId, { id: overlayId, revision: 1, status: 'draft', document: { title: 'Demo chat', kind: 'chat', behavior: { type: 'chat-list', limit: 6 }, template: '<template><p>{{ name }}: {{ message }}</p></template>' } }]]);
  // Declarative equivalents of the scripted starter templates in
  // tiktools-widget-template/templates: the site preview renders with
  // the Vue runtime compiler and cannot execute <script setup>, so the
  // demo keeps the same designs expressed without scripts. The real
  // defaults (host seeds, published widget files) are the scripted ones.
  const demoWidgetDefaults: Record<string, { title: string; behavior: Record<string, unknown>; template: string }> = {
    follow: { title: 'Follow alert', behavior: { type: 'alert', event: 'follow', visibleMs: 4000 }, template: "<template>\n  <div class=\"animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#22c55e] bg-[linear-gradient(135deg,#1f1f30,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <img v-if=\"avatarUrl\" :src=\"avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-14 w-14 shrink-0 rounded-full object-cover\" />\n    <div v-else class=\"flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#22c55e] text-xl font-extrabold text-[#101018]\">{{ name[0] }}</div>\n    <div class=\"min-w-0\">\n      <p :key=\"name\" class=\"animate-fade-in truncate text-xl font-extrabold\">{{ name }}</p>\n      <p class=\"text-sm text-[#ffffffb3]\">just followed!</p>\n    </div>\n  </div>\n</template>\n" },
    gift: { title: 'Gift alert', behavior: { type: 'gift-combo', visibleMs: 4000, comboTimeoutMs: 8000, minDiamonds: 1 }, template: "<template>\n  <div class=\"animate-pop flex items-center gap-4 rounded-md border-l-4 border-[#f5c518] bg-[linear-gradient(135deg,#2b2413,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <img v-if=\"giftIconUrl\" :key=\"gift\" :src=\"giftIconUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"animate-float h-20 w-20 shrink-0 rounded-md bg-[#23233a] object-contain\" />\n    <div v-else class=\"animate-float flex h-20 w-20 shrink-0 items-center justify-center rounded-md bg-[#23233a] text-[#f5c518]\">\n      <svg viewBox=\"0 0 24 24\" width=\"36\" height=\"36\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"3\" y=\"8\" width=\"18\" height=\"4\" rx=\"1\"/><path d=\"M12 8v13\"/><path d=\"M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7\"/><path d=\"M7.5 8a2.5 2.5 0 0 1 0-5C11 3 12 8 12 8s1-5 4.5-5a2.5 2.5 0 0 1 0 5\"/></svg>\n    </div>\n    <div class=\"min-w-0\">\n      <p class=\"truncate text-2xl font-extrabold\">{{ name }}</p>\n      <p class=\"text-lg text-[#ffffffcc]\">sent {{ gift }}</p>\n      <p class=\"text-sm text-[#ffffff80]\">{{ diamonds }} diamonds</p>\n    </div>\n    <span :key=\"count\" class=\"animate-pop ml-auto shrink-0 text-2xl font-extrabold text-[#f5c518]\">x{{ count }}</span>\n  </div>\n</template>\n" },
    chat: { title: 'Chat message', behavior: { type: 'chat-list', limit: 6 }, template: "<template>\n  <div class=\"animate-fade-in-left mb-2 flex items-start gap-3 rounded-md bg-[#16161ddb] px-4 py-3 text-white shadow-lg\">\n    <img v-if=\"avatarUrl\" :src=\"avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-9 w-9 shrink-0 rounded-full object-cover\" />\n    <div v-else class=\"flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-sm font-extrabold\">{{ name[0] }}</div>\n    <div class=\"min-w-0\">\n      <p class=\"truncate text-sm font-bold\">{{ name }}<span class=\"ml-2 text-xs font-normal text-[#ffffff80]\">{{ username }}</span></p>\n      <p class=\"text-sm text-[#ffffffd9]\">{{ message }}<img v-for=\"emote in emotes\" :key=\"emote.id\" :src=\"emote.imageUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"inline h-5 w-5 object-contain\" /></p>\n    </div>\n  </div>\n</template>\n" },
    share: { title: 'Share alert', behavior: { type: 'alert', event: 'share', visibleMs: 4000 }, template: "<template>\n  <div class=\"animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#22d3ee] bg-[linear-gradient(135deg,#1f1f30,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <img v-if=\"avatarUrl\" :src=\"avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-14 w-14 shrink-0 rounded-full object-cover\" />\n    <div v-else class=\"flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#22d3ee] text-xl font-extrabold text-[#101018]\">{{ name[0] }}</div>\n    <div class=\"min-w-0\">\n      <p :key=\"name\" class=\"animate-fade-in truncate text-xl font-extrabold\">{{ name }}</p>\n      <p class=\"text-sm text-[#22d3ee]\">shared the LIVE!</p>\n    </div>\n  </div>\n</template>\n" },
    subscribe: { title: 'Subscribe alert', behavior: { type: 'alert', event: 'subscribe', visibleMs: 5000 }, template: "<template>\n  <div class=\"animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#fb7185] bg-[linear-gradient(135deg,#2b1d2b,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <img v-if=\"avatarUrl\" :src=\"avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-14 w-14 shrink-0 rounded-full object-cover\" />\n    <div v-else class=\"flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#fb7185] text-xl font-extrabold text-[#101018]\">{{ name[0] }}</div>\n    <div class=\"min-w-0\">\n      <p class=\"text-xs font-bold tracking-widest text-[#fb7185] uppercase\">New subscriber</p>\n      <p :key=\"name\" class=\"animate-fade-in truncate text-xl font-extrabold\">{{ name }}</p>\n      <p class=\"text-sm text-[#ffffffb3]\">just subscribed!</p>\n    </div>\n  </div>\n</template>\n" },
    likes: { title: 'Top likes', behavior: { type: 'leaderboard', limit: 5 }, template: "<template>\n  <section class=\"animate-fade-in-up rounded-md bg-[linear-gradient(160deg,#221826,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <div class=\"mb-3 flex items-center gap-2\">\n      <svg viewBox=\"0 0 24 24\" width=\"18\" height=\"18\" fill=\"currentColor\" class=\"text-[#fb7185]\"><path d=\"M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z\"/></svg>\n      <h2 class=\"text-lg font-extrabold text-[#fb7185]\">Top likes</h2>\n    </div>\n    <ol class=\"grid gap-2\">\n      <li v-for=\"row in rows\" :key=\"row.rank\" class=\"animate-fade-in flex items-center gap-3 rounded-md bg-[#ffffff08] px-2 py-1\" :style=\"'animation-delay:' + row.rank * 90 + 'ms'\">\n        <span class=\"flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-extrabold\" :class=\"row.rank === 1 ? 'bg-[#ffd700] text-[#101018]' : row.rank === 2 ? 'bg-[#c7ccd6] text-[#101018]' : row.rank === 3 ? 'bg-[#e09a63] text-[#101018]' : 'bg-[#2a2a3a] text-white'\">{{ row.rank }}</span>\n        <img v-if=\"row.avatarUrl\" :src=\"row.avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-8 w-8 shrink-0 rounded-full object-cover\" />\n        <span v-else class=\"flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-xs font-extrabold\">{{ row.name[0] }}</span>\n        <span class=\"min-w-0 flex-1 truncate font-bold\">{{ row.name }}</span>\n        <span :key=\"row.count\" class=\"animate-pop font-extrabold text-[#fb7185]\">x{{ row.count }}</span>\n      </li>\n    </ol>\n    <p v-if=\"degraded\" class=\"mt-2 text-xs text-[#fbbf24]\">Ranking incomplete</p>\n  </section>\n</template>\n" },
    ranking: { title: 'Ranking', behavior: { type: 'ranking', rankingId: 'preview' }, template: "<template>\n  <section class=\"animate-fade-in-up rounded-md bg-[linear-gradient(160deg,#1b1b2c,#12121a)] px-5 py-4 text-white shadow-lg\">\n    <div class=\"mb-3 flex items-center gap-2\">\n      <svg viewBox=\"0 0 24 24\" width=\"18\" height=\"18\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"text-[#fb7185]\"><path d=\"M6 9H4.5a2.5 2.5 0 0 1 0-5H6\"/><path d=\"M18 9h1.5a2.5 2.5 0 0 0 0-5H18\"/><path d=\"M4 22h16\"/><path d=\"M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22\"/><path d=\"M14 14.66V17c0 .55.47.98.97 1.21C16.15 18.75 17 20.24 17 22\"/><path d=\"M18 2H6v7a6 6 0 0 0 12 0V2Z\"/></svg>\n      <h2 class=\"text-lg font-extrabold text-[#fb7185]\">Ranking</h2>\n      <span v-if=\"paused\" class=\"ml-auto rounded-full bg-[#fbbf2433] px-2 py-0 text-xs font-bold text-[#fbbf24]\">Paused</span>\n    </div>\n    <ol class=\"grid gap-2\">\n      <li v-for=\"row in rows\" :key=\"row.rank\" class=\"animate-fade-in relative flex items-center gap-3 overflow-hidden rounded-md bg-[#ffffff08] px-2 py-2\" :style=\"'animation-delay:' + row.rank * 90 + 'ms'\">\n        <span class=\"flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-extrabold\" :class=\"row.rank === 1 ? 'bg-[#ffd700] text-[#101018]' : row.rank === 2 ? 'bg-[#c7ccd6] text-[#101018]' : row.rank === 3 ? 'bg-[#e09a63] text-[#101018]' : 'bg-[#2a2a3a] text-white'\">{{ row.rank }}</span>\n        <img v-if=\"row.avatarUrl\" :src=\"row.avatarUrl\" alt=\"\" referrerpolicy=\"no-referrer\" class=\"h-8 w-8 shrink-0 rounded-full object-cover\" />\n        <span v-else class=\"flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-xs font-extrabold\">{{ row.label[0] }}</span>\n        <span class=\"min-w-0 flex-1 truncate font-bold\">{{ row.label }}</span>\n        <span class=\"text-xs text-[#ffffff80]\">{{ row.percent }}</span>\n        <span class=\"font-extrabold\">{{ row.score }}</span>\n        <span class=\"absolute bottom-0 left-0 h-0.5 bg-[#fb7185] transition-all duration-700\" :style=\"'width:' + row.percent\" />\n      </li>\n    </ol>\n  </section>\n</template>\n" },
    reveal: { title: 'Winner reveal', behavior: { type: 'reveal', rankingId: 'preview' }, template: "<template>\n  <div class=\"animate-zoom-in rounded-md bg-[linear-gradient(160deg,#2b2413,#12121a)] px-8 py-6 text-center text-white shadow-lg\">\n    <p class=\"text-xs font-bold tracking-widest text-[#fbbf24] uppercase\">Winner</p>\n    <p class=\"animate-pop animate-delay-200 mt-2 text-3xl font-extrabold\">{{ winner }}</p>\n  </div>\n</template>\n" },
  };
  const widgetDocuments = new Map<string, { id: string; title: string; behavior: Record<string, unknown>; template: string; updatedAt: number }>(
    Object.entries(demoWidgetDefaults).map(([kind, doc]) => [`default-${kind}`, { id: `default-${kind}`, ...clone(doc), updatedAt: DEMO_AT }]),
  );
  let widgetSequence = 0;
  const resource = (kind: string, id: string): ResourceVersion => ({ kind: 'automation', scope: kind, id, revision: versions.get(`${kind}:${id}`) ?? (rows(kind).some((r) => r.id === id) ? '1' : '0') });
  function rows(kind: string): Array<LiveAction | LiveEvent> {
    if (kind !== 'action' && kind !== 'event') throw new DemoRpcError('invalid_params', 'Expected action or event.');
    return kind === 'action' ? snapshot.actions : snapshot.events;
  }
  function trace(name: string, p: Record<string, unknown>): void {
    if (disposed) throw new DemoRpcError('transport', 'Demo disposed.');
    // Keep a bounded diagnostic trace without retaining visitor source,
    // credentials or megabyte-sized request objects after dispatch.
    state.calls.push({ method: name, params: { bytes: new TextEncoder().encode(JSON.stringify(p)).length } });
    if (state.calls.length > 160) state.calls.shift();
  }
  function add<R>(name: string, run: (p: Record<string, unknown>, meta?: RequestMetadata) => R, destructive = false) {
    methods[name] = demoMethod(name, objectParams, (p, meta) => {
      trace(name, p);
      const result = clone(run(p, meta));
      committed.add(name);
      return { result };
    }, destructive);
  }
  function addAsync<R>(name: string, run: (p: Record<string, unknown>, meta?: RequestMetadata) => Promise<R>, destructive = false) {
    methods[name] = demoMethod(name, objectParams, async (p, meta) => {
      trace(name, p);
      const result = clone(await run(p, meta));
      committed.add(name);
      return { result };
    }, destructive);
  }
  const status = () => ({ origin: null, state: signedIn ? 'signed-in' : 'signed-out', accountId: signedIn ? 'demo-account' : null, displayName: 'Demo', persistence: 'memory-only', error: null });
  const syncStatus = () => ({ enabled: state.sync.enabled, signedIn, syncing: false, pending: state.variableComparisons.length, conflicts: [], lastSyncedAt: state.sync.lastSyncedAt ?? null, lastError: null });
  add('system.info', () => ({ name: 'tiktools-demo', version: '4.2.2', features: { persistence: false }, demo: true }));
  add('system.health', () => ({ liveIngress: { received: ticks, decoded: ticks, accepted: ticks, processed: ticks, effects: { queued: 0, dropped: 0 } }, liveDedup: { duplicates: 0 }, liveTotals: { unknownMethods: {} } }));
  add('app.state.get', (p) => ({ state: Object.fromEntries(Object.entries(state.appState).filter(([key]) => !Array.isArray(p.keys) || p.keys.includes(key))) }));
  add('app.state.set', (p) => { const key = bounded(p.key, 'key'); const value = bounded(p.value, 'value', 262144); if ((!Object.hasOwn(state.appState, key) && Object.keys(state.appState).length >= 128) || new TextEncoder().encode(JSON.stringify({ ...state.appState, [key]: value })).length > 512 * 1024) fail('Demo storage is full.'); Object.defineProperty(state.appState, key, { value, enumerable: true, configurable: true, writable: true }); return { ok: true }; }, true);
  const updateStatus = () => ({ currentVersion: '4.2.2', availableVersion: null, channel: 'stable', state: 'idle', installationType: 'development', installSupported: false, checkSupported: false, downloadedBytes: 0, totalBytes: null, progress: null, releaseNotes: null, lastChecked: null, error: null });
  add('app.update.status', updateStatus);
  add('app.update.preferences.get', () => ({ channel: 'stable', automaticChecks: false, notifications: false, lastChecked: 0, lastAttempt: 0 }));
  add('app.update.check', () => fail('The public demo does not contact update feeds.'));
  add('app.update.install', () => fail('Installation requires the desktop application.'));
  add('automation.library.snapshot', () => { throw new DemoRpcError('capability_unavailable', 'The demo uses the memory host.'); });
  methods['automation.snapshot'] = demoMethod('Read the simulated automation snapshot', objectParams, () => ({ result: clone(snapshot), meta: { resourceVersions: [...snapshot.actions.map((r) => resource('action', r.id)), ...snapshot.events.map((r) => resource('event', r.id))] } }));
  methods['automation.get'] = demoMethod('Read an automation record', objectParams, (p) => {
    const kind = bounded(p.kind ?? 'event', 'kind'); const id = bounded(p.id, 'id'); const row = rows(kind).find((r) => r.id === id);
    if (!row) throw new DemoRpcError('automation_not_found', 'Record does not exist.');
    return { result: clone(row), meta: { resourceVersions: [resource(kind, id)] } };
  });
  for (const operation of ['create', 'update', 'delete', 'enable', 'disable'] as const) methods[`automation.${operation}`] = demoMethod(`Simulate automation ${operation}`, objectParams, (p, meta) => {
    const kind = bounded(p.kind ?? 'event', 'kind'); const record = operation === 'create' || operation === 'update' ? objectParams(p.record) : undefined;
    const id = bounded(p.id ?? record?.id, 'id'); const list = rows(kind); const recordKind: 'action' | 'event' = kind === 'action' ? 'action' : 'event'; const index = list.findIndex((r) => r.id === id); const before = resource(kind, id);
    if (record && record.id !== id) throw new DemoRpcError('invalid_params', 'The record identity must match the requested identity.');
    if (record && new TextEncoder().encode(JSON.stringify(record)).length > 8192) throw new DemoRpcError('too_large', 'Demo record exceeds its byte limit.');
    if (!versions.has(`${kind}:${id}`) && versions.size >= 512) fail('Demo revision limit reached; reset the scenario.');
    if (meta?.expectedRevision !== undefined && meta.expectedRevision !== before.revision) throw new DemoRpcError('revision_conflict', 'Record changed; reload the comparison.', { resourceVersions: [before] });
    if (operation === 'create' ? index >= 0 : index < 0) throw new DemoRpcError('revision_conflict', 'Record existence changed.');
    if (list.length >= 100 && operation === 'create') fail('Demo record limit reached.');
    if (record && (typeof record.name !== 'string' || record.name.length > 200 || (kind === 'action' ? typeof record.typeId !== 'string' || !record.config : typeof record.trigger !== 'string' || !Array.isArray(record.actionIds) || !Array.isArray(record.filters)))) throw new DemoRpcError('invalid_params', 'Invalid automation record.');
    if (operation === 'delete') { list.splice(index, 1); if (kind === 'action') for (const event of snapshot.events) event.actionIds = event.actionIds.filter((v) => v !== id); }
    else if (operation === 'create') list.push(clone(asLiveRecord(record, recordKind)));
    else if (operation === 'update') list[index] = clone(asLiveRecord(record, recordKind));
    else {
      const target = list[index];
      if (target !== undefined) target.enabled = operation === 'enable';
    }
    versions.set(`${kind}:${id}`, String(BigInt(before.revision) + 1n));
    committed.add(`automation.${operation}`);
    return { result: operation === 'delete' ? { id, deleted: true } : clone(list.find((r) => r.id === id)), meta: { resourceVersions: [resource(kind, id)], ...(meta?.commandId ? { command: { commandId: meta.commandId, state: 'succeeded' as const, committedAt: DEMO_AT + ticks } } : {}) } };
  }, true);
  add('automation.runs', () => ({ runs: state.automationRuns }));
  function sample(type: AutomationEvent['type'] = 'tiktok.chat'): AutomationEvent {
    return { id: `demo-message-${ticks}`, type, timestamp: DEMO_AT + ticks * demoTiming.tickMs, user: { uniqueId: 'luna', nickname: 'Luna', secUid: 'demo', userId: '1', avatarUrl: null, isSubscriber: true, isModerator: false }, data: { comment: ticks % 2 ? '!hello' : 'Hello TikTools!', giftName: 'Rose', repeatCount: 1, diamondCount: 1 }, creator: { uniqueId: 'demo_creator', roomId: 'demo-room' } };
  }
  function runAction(action: LiveAction, eventId?: string, test = true, event = sample()): BehaviorRun {
    if (runSequence >= 10000) fail('Demo execution limit reached; reset the scenario.');
    const ok = action.typeId === 'core.log' && !logError;
    const summary = ok ? bounded(action.config.message ?? 'Demo log', 'message', 2000).replace(/\{\{\s*([^}]+?)\s*\}\}/g, (placeholder, rawPath: string) => {
      const path = rawPath.trim();
      if (!path.startsWith('globals.')) return renderTemplate(placeholder, event);
      const name = path.slice(8); const value = Object.hasOwn(state.typedGlobals, name) ? state.typedGlobals[name] : undefined;
      return value ? value.type === 'secret' ? '••••••••' : variableText(value) : '';
    }) : logError && action.typeId === 'core.log' ? 'Demo: simulated action failure. Disable the failure simulation to retry.' : 'Demo: external effects and scripts are unavailable.';
    const run: BehaviorRun = { id: `demo-run-${++runSequence}`, at: DEMO_AT + ticks * demoTiming.tickMs, status: ok ? 'ok' : 'error', actionId: action.id, actionName: action.name, eventId, summary, durationMs: 1, test, logs: [summary], ...(ok ? {} : { error: summary }), eventSource: test ? 'sample' : 'live' };
    state.automationRuns.push({ ...run }); if (state.automationRuns.length > 60) state.automationRuns.shift(); return run;
  }
  add('automation.test', (p) => {
    const record = objectParams(p.record);
    if (p.kind === 'action') {
      if (!isLiveAction(record)) throw new DemoRpcError('invalid_params', 'Invalid action record.');
      return runAction(record);
    }
    if (!isLiveEvent(record)) throw new DemoRpcError('invalid_params', 'Invalid event record.');
    const action = snapshot.actions.find((r) => record.actionIds.includes(r.id));
    if (!action) throw new DemoRpcError('invalid_params', 'Choose a configured log action first.');
    return runAction(action, record.id);
  });
  add('automation.fire', (p) => {
    const event = objectParams(p.record);
    if (!isLiveEvent(event)) return fail('Invalid event record.');
    const action = snapshot.actions.find((r) => event.actionIds.includes(r.id));
    if (!action) return fail('Choose an action.');
    const run = runAction(action, event.id);
    return { trigger: event.trigger, eventSource: 'sample', pinned: true, matched: 1, draftMatched: 1, status: run.status, summary: run.summary, durationMs: 1 };
  });
  add('automation.script.analyze', () => fail('Visitor code is never analyzed or executed in this demo.'));
  let relaySession: LiveRelaySession | null = null;
  let relayGeneration = 0;
  const closeRelaySession = (): void => {
    relayGeneration += 1;
    const session = relaySession;
    relaySession = null;
    session?.close();
  };
  // Real-live event adaptation: upstream normalized events become the same
  // topics the simulated playback emits, so the feed, rankings and viewer
  // statistics render real activity without any UI branch. Points and
  // automations stay simulated: real viewers have no demo leaderboard rows.
  let relayCursor = 0;
  const relayLikes = new Map<string, { total: number; uniqueId: string; nickname: string; userId: string; avatarUrl?: string }>();
  const relayViewerLabel = (user: { uniqueId: string; nickname: string }): string => user.uniqueId || user.nickname || 'unknown';
  function emitRelayEvents(events: RelayLiveEvent[], creatorId: string): void {
    if (disposed) return;
    const roomId = state.liveStatus.roomId ?? 'demo-room';
    let likesChanged = false;
    for (const item of events) {
      if (item.type === 'unknown') continue;
      if (item.type === 'roomUser') {
        wire.emitTopic('room.stats', {
          viewers: item.viewers,
          totalUsers: item.totalUser,
          topViewers: item.topViewers.map((viewer) => ({
            rank: viewer.rank, score: viewer.score, delta: viewer.delta,
            uniqueId: relayViewerLabel(viewer.user), nickname: viewer.user.nickname, userId: viewer.user.userId,
            ...(viewer.user.avatarUrl ? { avatarUrl: viewer.user.avatarUrl } : {}),
          })),
        });
        continue;
      }
      if (item.type === 'social' && item.action !== 1 && item.action !== 3) continue;
      relayCursor += 1;
      const user = item.user;
      const author = relayViewerLabel(user);
      const event: UiEvent = {
        kind: 'chat', author, nickname: user.nickname, text: '',
        ...(user.avatarUrl ? { avatarUrl: user.avatarUrl } : {}),
        msgId: item.msgId, correlationId: item.msgId, feedCursor: relayCursor,
        roomId, creatorId, isHistory: item.isHistory === true,
      };
      if (item.type === 'chat') {
        event.text = item.comment;
        event.sourceType = 'tiktok.chat';
        if (item.emotes?.length) event.emotes = item.emotes;
      } else if (item.type === 'emoteChat') {
        event.sourceType = 'tiktok.chat';
        if (item.emotes?.length) event.emotes = item.emotes;
      } else if (item.type === 'gift') {
        event.kind = 'gift';
        event.text = item.giftName;
        event.i18nKey = 'giftSent';
        event.sourceType = 'tiktok.gift';
        event.giftDetails = {
          giftId: item.giftId, name: item.giftName, count: item.repeatCount,
          diamonds: item.diamondCount * item.repeatCount,
          ...(item.giftIconUrl ? { imageUrl: item.giftIconUrl } : {}),
          groupId: item.groupId, repeatEnd: item.repeatEnd, streakable: item.streakable === true,
        };
      } else if (item.type === 'like') {
        event.kind = 'like';
        event.text = `${item.count} likes`;
        event.i18nKey = 'likeSent';
        event.sourceType = 'tiktok.like';
        event.likeCount = item.count;
        const key = user.userId || author;
        const previous = relayLikes.get(key)?.total ?? 0;
        event.likeUserTotal = previous + item.count;
        event.likeViewerKey = key;
        relayLikes.set(key, { total: event.likeUserTotal, uniqueId: author, nickname: user.nickname, userId: user.userId, ...(user.avatarUrl ? { avatarUrl: user.avatarUrl } : {}) });
        likesChanged = true;
      } else if (item.type === 'member') {
        event.kind = 'member';
        event.text = 'Joined the LIVE';
        event.i18nKey = 'joinedLive';
        event.sourceType = 'tiktok.join';
      } else if (item.type === 'social') {
        event.kind = 'social';
        event.text = item.action === 1 ? 'Followed the creator' : 'Shared the LIVE';
        event.i18nKey = item.action === 1 ? 'followedCreator' : 'sharedLive';
        event.sourceType = item.action === 1 ? 'tiktok.follow' : 'tiktok.share';
      } else continue;
      wire.emitTopic('live.ui-event', { event, cursor: relayCursor, sequence: relayCursor });
    }
    if (likesChanged) {
      const leaders = [...relayLikes.values()]
        .sort((left, right) => right.total - left.total)
        .slice(0, 10)
        .map((viewer, index) => ({
          rank: index + 1, score: viewer.total, uniqueId: viewer.uniqueId,
          nickname: viewer.nickname, userId: viewer.userId,
          ...(viewer.avatarUrl ? { avatarUrl: viewer.avatarUrl } : {}),
        }));
      wire.emitTopic('live.likes-ranking', { creatorId, roomId, leaders });
    }
  }
  add('live.status', () => state.liveStatus);
  addAsync('live.connect', async (p) => {
    const uniqueId = bounded(p.uniqueId ?? 'demo_creator', 'uniqueId', 64);
    if (connectionExample.kind !== 'normal') {
      state.liveStatus.connected = false;
      wire.emitTopic('live.error', { phase: connectionExample.kind, message: connectionExample.message });
      throw new DemoRpcError(connectionExample.kind === 'offline' ? 'creator_offline' : 'authentication_required', connectionExample.message);
    }
    if (!options.liveRelay || uniqueId === 'demo_creator') {
      state.liveStatus = { connected: true, uniqueId, roomId: 'demo-room', connectionId: 'demo-connection', native: false };
      wire.emitTopic('live.connected', state.liveStatus);
      return state.liveStatus;
    }
    if (typeof p.sessionCookie === 'string' && p.sessionCookie.trim()) {
      throw new DemoRpcError('authentication_required', 'The public browser demo only supports guest LIVE access; do not enter a session cookie.');
    }
    closeRelaySession();
    state.liveStatus.connected = false;
    relayLikes.clear();
    const generation = relayGeneration;
    const session = await openLiveRelay(uniqueId, LIVE_RELAY_API_URL, {
      onEvents: (events) => {
        if (!disposed && generation === relayGeneration) emitRelayEvents(events, uniqueId);
      },
    });
    if (disposed || generation !== relayGeneration) {
      session.close();
      throw new DemoRpcError('superseded', 'The LIVE connection was replaced before it finished opening.');
    }
    relaySession = session;
    session.setCloseHandler((code, reason) => {
      if (relaySession !== session) return;
      relaySession = null;
      state.liveStatus.connected = false;
      wire.emitTopic('live.disconnected', { code, reason });
    });
    state.liveStatus = { connected: true, uniqueId, roomId: session.roomId, connectionId: `cloudflare-${session.roomId}`, native: false };
    wire.emitTopic('live.connected', state.liveStatus);
    if (session.snapshot) {
      wire.emitTopic('room.stats', {
        viewers: session.snapshot.viewers,
        totalUsers: session.snapshot.totalUsers,
        topViewers: [],
      });
      if (session.snapshot.gifts.length > 0) wire.emitTopic('gifts.catalog', { gifts: session.snapshot.gifts });
    }
    return state.liveStatus;
  });
  add('live.disconnect', () => { closeRelaySession(); state.liveStatus.connected = false; wire.emitTopic('live.disconnected', {}); return state.liveStatus; });
  // Explore panel pagination threads the worker's opaque server cursor through
  // the numeric offset contract: the offset's value is only a key the client
  // echoes back, never an arithmetic position.
  const channelCursors = new Map<string, string>();
  addAsync('live.channels', async (p) => {
    if (!options.liveRelay) return { rooms: [], nextOffset: null, fetchedAt: DEMO_AT, source: 'demo' };
    const keyword = typeof p.keyword === 'string' ? p.keyword.trim() : '';
    const offset = typeof p.offset === 'number' && Number.isInteger(p.offset) && p.offset > 0 ? p.offset : 0;
    const cursor = offset === 0 ? null : channelCursors.get(`${keyword}::${offset}`) ?? null;
    if (offset > 0 && cursor === null) {
      // A continuation the host never issued — a reset landed mid-pagination,
      // or the client jumped — ends the list gracefully instead of erroring.
      return { rooms: [], nextOffset: null, fetchedAt: Date.now(), source: 'tiktok-live-search' };
    }
    const page = await fetchLiveDiscoveryPage(LIVE_RELAY_API_URL, keyword, cursor);
    let nextOffset: number | null = null;
    if (page.nextCursor !== null) {
      const serverOffset = Number(page.nextCursor.split(':')[0]);
      nextOffset = Number.isSafeInteger(serverOffset) && serverOffset > offset ? serverOffset : offset + Math.max(1, page.rooms.length);
      channelCursors.set(`${keyword}::${nextOffset}`, page.nextCursor);
      if (channelCursors.size > 100) channelCursors.clear();
    }
    return { rooms: page.rooms, nextOffset, fetchedAt: Date.now(), source: 'tiktok-live-search' };
  });
  const monitor = { enabled: false, phase: 'stopped', uniqueId: 'demo_creator', pollIntervalSeconds: 30, checks: 0, failures: 0, lastCheckedAt: null as number | null, nextCheckAt: null as number | null, lastError: null };
  add('live.monitor.status', () => monitor);
  add('live.monitor.start', (p) => { Object.assign(monitor, { enabled: true, phase: 'waiting', uniqueId: bounded(p.uniqueId, 'uniqueId', 64), checks: monitor.checks + 1, lastCheckedAt: DEMO_AT }); return monitor; });
  add('live.monitor.stop', () => { Object.assign(monitor, { enabled: false, phase: 'stopped' }); return monitor; });
  add('creators.get', () => ({ creator: state.creator })); add('creators.recent', () => ({ creators: state.recentCreators })); add('gifts.list', () => ({ gifts: state.gifts }));
  add('points.config.get', () => state.pointsConfig); add('points.config.set', (p) => { for (const [key, value] of Object.entries(p)) if (Object.hasOwn(state.pointsConfig, key) && ['number', 'boolean', 'string'].includes(typeof value)) state.pointsConfig[key] = typeof value === 'number' ? safeNumber(value) : value; return state.pointsConfig; });
  add('points.leaderboard', () => ({ viewers: board() }));
  add('points.adjust', (p) => { const viewer = state.leaderboard.find((v) => v.uniqueId === p.uniqueId); if (!viewer) throw new DemoRpcError('not_found', 'Unknown demo viewer.'); viewer.points = Math.max(0, safeNumber(viewer.points) + safeNumber(p.delta)); viewer.level = Math.floor(Number(viewer.points) / Math.max(10, safeNumber(state.pointsConfig.pointsPerLevel, 100))) + 1; return { ok: true }; });
  add('points.reset', () => { for (const v of state.leaderboard) { v.points = 0; v.level = 1; } return { ok: true }; });
  add('analytics.summary', (p) => ({ summary: { creatorUniqueId: p.creatorUniqueId, startDay: p.startDay, endDay: p.endDay, totals, days: [{ day: p.startDay, ...totals }], hours: [], sessions: 1, sessionList: [{ startedAt: Number(p.startDay) * 86400 + 43200, endedAt: Number(p.startDay) * 86400 + 61200, ...totals }], audience: { activeViewers: state.leaderboard.length, newViewers: Math.max(1, Math.floor(state.leaderboard.length / 2)) }, topViewers: state.leaderboard.map((viewer) => ({ uniqueId: viewer.uniqueId, chats: viewer.totalChats, gifts: viewer.totalCoins, diamonds: viewer.totalCoins, likes: viewer.totalLikes, shares: viewer.totalShares, interactions: Number(viewer.totalChats) + Number(viewer.totalCoins) + Number(viewer.totalLikes) + Number(viewer.totalShares), lastSeen: viewer.lastSeen })) } }));
  add('globals.list', () => ({ globals: state.globals }));
  const variables = () => ({ revision: state.typedGlobalsRevision ?? 'a'.repeat(64), variables: state.typedGlobals });
  add('globals.typed.list', variables);
  add('globals.typed.replace', (p) => { if (p.expectedRevision !== variables().revision) throw new DemoRpcError('conflict', 'Variables changed.'); const next = objectParams(p.variables); if (Object.keys(next).length > 60 || !Object.values(next).every(isRuntimeVariable)) throw new DemoRpcError('invalid_params', 'Invalid demo variables.'); state.typedGlobals = clone(next as Record<string, RuntimeVariable>); state.globals = Object.fromEntries(Object.entries(state.typedGlobals).map(([key, value]) => [key, variableText(value)])); state.typedGlobalsRevision = (BigInt(`0x${variables().revision}`) + 1n).toString(16).padStart(64, '0'); return variables(); });
  add('processors.status', () => ({ processors: [] }));
  add('cloud.status', status); add('cloud.restore', status); add('cloud.logout', () => { signedIn = false; return status(); });
  const demoBackup = () => ({ schemaVersion: 1, createdAt: new Date().toISOString(), legacySync: { records: [] }, workspaceSync: { schemaVersion: 2, cursor: 0, records: [] }, library: { items: [] }, mediaLibrary: { documents: [] }, assets: { items: [] } });
  const count = (value: unknown): number => Array.isArray(value) ? value.length : 0;
  const demoBackupSummary = (p: Record<string, unknown>) => {
    const manifest = (p.manifest ?? {}) as Record<string, Record<string, unknown>>;
    return { mode: 'replace', dryRun: p.dryRun === true, applied: p.dryRun !== true,
      legacySync: count(manifest.legacySync?.records), workspaceSync: count(manifest.workspaceSync?.records),
      library: count(manifest.library?.items), mediaLibrary: count(manifest.mediaLibrary?.documents),
      assets: count(manifest.assets?.items) };
  };
  add('cloud.backup.create', demoBackup); add('cloud.backup.preview', demoBackupSummary); add('cloud.backup.restore', demoBackupSummary);
  const demoBackups: Array<Record<string, unknown>> = [];
  add('cloud.backup.list', () => ({ items: demoBackups }));
  add('cloud.backup.createNamed', (p) => {
    const item = { id: `demo-${demoBackups.length + 1}`, name: String(p.name ?? 'Backup'),
      createdAt: new Date().toISOString(), sizeBytes: 0, workspaceSync: 0, library: 0, mediaLibrary: 0, assets: 0 };
    demoBackups.unshift(item);
    return item;
  });
  add('cloud.plan.get', () => ({
    plan: 'free',
    limits: { maxRecords: 1000, maxBytes: 8_388_608, maxAssets: 200, maxAssetsBytes: 33_554_432, maxOverlays: 50, maxOverlayBytes: 16_777_216, maxBackups: 3, maxBackupBytes: 16_777_216 },
    usage: { records: 0, recordBytes: 0, assets: 0, assetBytes: 0, overlays: 0, overlayBytes: 0, backups: demoBackups.length, backupBytes: 0 },
  }));
  add('cloud.backup.get', () => demoBackup());
  add('cloud.backup.delete', (p) => {
    const index = demoBackups.findIndex((backup) => backup.id === p.id);
    if (index >= 0) demoBackups.splice(index, 1);
    return { deleted: true };
  });
  add('cloud.backup.restoreStored', demoBackupSummary);
  add('cloud.login.reserve', () => ({ operationId: 'demo-login' })); add('cloud.login.begin', () => ({ browserUrl: '#demo-account' })); add('cloud.login.open', () => null); add('cloud.login.complete', () => { signedIn = true; return status(); }); add('cloud.login.cancel', status);
  add('sync.status', syncStatus); add('sync.configure', (p) => { state.sync.enabled = p.enabled === true; return syncStatus(); });
  add('sync.v2.selected', () => true);
  add('sync.v2.section', (p) => { if (p.section !== 'plugins') fail('This Cloud section is unavailable in the demo.'); return { pushed: 0, pulled: 0, workspacePending: 0, availableRecords: 0, conflicts: [], moreQueued: false }; });
  add('sync.v2.changes.list', () => []); add('sync.v2.variables.review', () => ({ changes: state.variableComparisons })); add('sync.v2.variables.fetch', () => ({ conflicts: [] }));
  for (const operation of ['send', 'apply', 'withdraw']) add(`sync.v2.variables.${operation}`, (p) => {
    const row = state.variableComparisons.find((r) => r.review === p.review); if (!row) throw new DemoRpcError('conflict', 'The displayed comparison is no longer current.');
    if (operation === 'apply') { if (row.cloud) state.typedGlobals[row.name] = clone(row.cloud); else delete state.typedGlobals[row.name]; state.typedGlobalsRevision = (BigInt(`0x${variables().revision}`) + 1n).toString(16).padStart(64, '0'); }
    state.globals = Object.fromEntries(Object.entries(state.typedGlobals).map(([key, value]) => [key, variableText(value)])); state.variableComparisons = state.variableComparisons.filter((r) => r !== row); return operation === 'apply' ? null : { conflicts: [] };
  });
  add('catalog.items', () => ({ items: [], nextCursor: null, dataState: 'ready' })); add('catalog.mine', () => ({ items: [], nextCursor: null, dataState: 'ready' })); add('cloudLibrary.list', () => ({ items: [], nextCursor: null }));
  add('registry.list', () => ({ registries: [] })); add('registry.defaults.get', () => ({ channel: 'stable', autoUpdate: 'notify', checkIntervalHours: 12, allowSideload: false }));
  add('plugins.packages.receipts', () => ({ receipts: [] })); add('plugins.jobs.list', () => ({ jobs: [] })); add('plugins.updates.list', () => ({ updates: [], checkedAt: DEMO_AT, errors: [] }));
  add('plugins.settings.get', (p) => { const pluginId = bounded(p.pluginId, 'pluginId'); const settings = Object.hasOwn(state.pluginSettings, pluginId) ? state.pluginSettings[pluginId] : undefined; if (!settings) throw new DemoRpcError('not_found', 'Unknown plugin.'); return { pluginId, ...settings }; });
  add('plugins.settings.set', (p) => { const pluginId = bounded(p.pluginId, 'pluginId'); const settings = Object.hasOwn(state.pluginSettings, pluginId) ? state.pluginSettings[pluginId] : undefined; if (!settings) throw new DemoRpcError('not_found', 'Unknown plugin.'); const values = objectParams(p.values); settings.values = { enabled: values.enabled === true, volume: Math.max(0, Math.min(100, safeNumber(values.volume, 50))) }; return { pluginId, ...settings }; });
  add('plugins.health', (p) => ({ pluginId: p.pluginId, ...(state.pluginHealth[String(p.pluginId)] ?? { ok: false, error: 'No simulated service.', latencyMs: 0 }) }));
  add('plugins.action.execute', () => fail('Plugin effects require the real host. Demo log actions remain available.'));
  add('plugins.toggle', (p) => { const plugin = snapshot.plugins.find((v) => v.descriptor.id === p.pluginId); if (!plugin) throw new DemoRpcError('not_found', 'Unknown plugin.'); plugin.enabled = p.enabled === true; return { ok: true }; });
  for (const operation of ['enable', 'disable', 'install.set', 'uninstall']) add(`plugins.${operation}`, (p) => { const plugin = snapshot.plugins.find((v) => v.descriptor.id === p.pluginId); if (!plugin) throw new DemoRpcError('not_found', 'Unknown plugin.'); if (operation === 'enable' || operation === 'disable') plugin.enabled = operation === 'enable'; else plugin.installed = operation === 'install.set' && p.installed === true; return { ok: true }; });
  add('sync.v2.stagePluginSettings', () => null);
  add('automation.set_enablement', (p) => { if (!Array.isArray(p.updates) || p.updates.length > 200) throw new DemoRpcError('invalid_params', 'Invalid enablement batch.'); let updated = 0; const missing: Array<{ kind: string; id: string }> = []; for (const value of p.updates) { const update = objectParams(value); const kind = bounded(update.kind, 'kind'); const id = bounded(update.id, 'id'); const row = rows(kind).find((r) => r.id === id); if (!row) missing.push({ kind, id }); else { row.enabled = update.enabled === true; updated++; } } return { updated, missing }; });
  add('widgets.status', () => ({ state: 'ready', port: 17452, error: null }));
  add('widgets.documentsList', () => [...widgetDocuments.values()].map((doc) => ({ id: doc.id, title: doc.title, behaviorType: String(doc.behavior.type ?? ''), hasScript: /<script[\s>]/.test(doc.template), updatedAt: doc.updatedAt })));
  add('widgets.documentsGet', (p) => { const doc = widgetDocuments.get(bounded(p.id, 'id')); if (!doc) throw new DemoRpcError('not_found', 'Widget document not found.'); return clone(doc); });
  add('widgets.documentsCreate', (p) => { const kind = bounded(p.kind, 'kind'); const seed = demoWidgetDefaults[kind]; if (!seed) throw new DemoRpcError('invalid_params', 'Unknown widget kind.'); const id = `demo-doc-${++widgetSequence}`; const doc = { id, ...clone(seed), updatedAt: DEMO_AT }; widgetDocuments.set(id, doc); return clone(doc); });
  add('widgets.documentsSave', (p) => { const id = bounded(p.id, 'id'); const doc = { id, title: bounded(p.title, 'title', 120), behavior: objectParams(p.behavior), template: bounded(p.template, 'template', 32768), updatedAt: DEMO_AT }; widgetDocuments.set(id, doc); return { id, diagnostics: [], updatedAt: DEMO_AT }; });
  add('widgets.documentsDelete', (p) => { widgetDocuments.delete(bounded(p.id, 'id')); return { ok: true }; });
  add('widgets.documentsEnsure', (p) => {
    const kind = bounded(p.kind, 'kind');
    const rankingId = bounded(p.rankingId, 'rankingId');
    const found = [...widgetDocuments.values()].find((doc) => doc.behavior.type === kind && doc.behavior.rankingId === rankingId);
    if (found) return clone(found);
    const seed = demoWidgetDefaults[kind];
    if (!seed) throw new DemoRpcError('invalid_params', 'Unknown widget kind.');
    const doc = { id: `demo-doc-${++widgetSequence}`, ...clone(seed), behavior: { ...seed.behavior, rankingId }, updatedAt: DEMO_AT };
    widgetDocuments.set(doc.id, doc);
    return clone(doc);
  });
  add('widgets.copyDocumentUrl', () => ({ ok: true, simulated: true }));
  add('bundles.assets.list', () => ({ items: [], nextCursor: null }));
  add('bundles.overlays.list', () => ({ items: [...overlays.values()].map((o) => ({ id: o.id, kind: String(o.document.kind ?? 'chat'), name: String(o.document.title ?? 'Overlay'), revision: o.revision, status: o.status, createdAt: new Date(DEMO_AT).toISOString(), updatedAt: new Date(DEMO_AT).toISOString(), elementCount: 1 })), nextCursor: null }));
  add('bundles.overlays.read', (p) => { const row = overlays.get(String(p.id)); if (!row) throw new DemoRpcError('not_found', 'Overlay not found.'); return row; });
  for (const operation of ['create', 'revise']) add(`bundles.overlays.${operation}`, (p) => { const document = clone(objectParams(p.document)); if (typeof document.title !== 'string' || document.title.trim() === '') throw new DemoRpcError('invalid_params', 'Invalid overlay document.'); const id = operation === 'create' ? `00000000-0000-4000-8000-${String(++overlaySequence).padStart(12, '0')}` : bounded(p.id, 'id'); const before = overlays.get(id); if (operation === 'revise' && (!before || before.revision !== p.expectedRevision)) throw new DemoRpcError('revision_conflict', 'Overlay changed.'); if (overlays.size >= 20) fail('Demo overlay limit reached.'); const row = { id, document, revision: (before?.revision ?? 0) + 1, status: 'draft' }; overlays.set(id, row); return { id, revision: row.revision, status: row.status }; });
  add('bundles.overlays.delete', (p) => { overlays.delete(String(p.id)); return { id: p.id, deleted: true }; });
  add('teams.accessible.list', () => ({ items: [] })); add('teams.hosts.list', () => ({ items: [] })); add('teams.devices.list', () => ({ items: [] }));
  add('teams.host.status', () => ({ state: 'stopped', hostId: null, lastError: null }));
  for (const method of ['teams.hosts.create', 'teams.invitations.redeem']) add(method, () => fail('Cloud teams and cross-device joins require a matching native host and backend.'));
  // Feed internally provisions definitions; the hidden Rankings product remains gated.
  const rankings = new Map<string, Record<string, unknown>>();
  add('rankings.list', () => ({ rankings: [...rankings.values()] })); add('rankings.create', (p) => { if (rankings.size >= 16) fail('Demo ranking limit reached.'); rankings.set(bounded(p.id, 'id'), p); return { ranking: p }; }); add('rankings.update', (p) => { const definition = objectParams(p.definition); const id = bounded(definition.id, 'id'); if (!rankings.has(id)) throw new DemoRpcError('not_found', 'Unknown ranking.'); rankings.set(id, definition); return { ranking: definition }; }); add('rankings.snapshot', (p) => ({ id: p.id, entries: [], total: 0, revision: 0 }));
  add('ui.feed.backfill', (p) => { const events = (state.feedJournal ?? []).filter((row) => row.cursor > safeNumber(p.after)).slice(0, 60); return { oldestCursor: state.feedJournal?.[0]?.cursor ?? 0, latestCursor: ticks, depth: state.feedJournal?.length ?? 0, gap: false, truncated: false, events }; });
  const wire = createDemoTransport(methods);
  function step(): boolean {
    if (disposed || !state.liveStatus.connected || ticks >= demoLimits.maxTicks || wire.diagnostics().queuedResponses > 20) return false;
    if (ticks === 0) wire.emitTopic('live.connected', state.liveStatus);
    ticks += 1;
    const { event, data, type } = demoActivity(ticks, locale);
    const viewer = state.leaderboard.find((user) => user.uniqueId === event.author);
    if (!viewer) return false;
    const config = state.pointsConfig;
    const rate = type === 'tiktok.chat' ? 'pointsPerChat' : type === 'tiktok.gift' ? 'pointsPerCoin' : type === 'tiktok.like' ? 'pointsPerLike' : type === 'tiktok.follow' ? 'pointsPerFollow' : type === 'tiktok.share' ? 'pointsPerShare' : 'pointsPerJoin';
    const units = event.giftDetails?.diamonds ?? event.likeCount ?? 1;
    const base = config[`${rate}Enabled`] === true ? Math.max(0, safeNumber(config[rate])) * units : 0;
    const bonus = viewer.isSubscriber ? Math.max(0, safeNumber(config.subBonusMultiplier)) / 100 : 0;
    const delta = Number((base * (1 + bonus)).toFixed(2));
    viewer.points = Number((Number(viewer.points) + delta).toFixed(2));
    viewer.level = Math.floor(Number(viewer.points) / Math.max(10, safeNumber(config.pointsPerLevel, 100))) + 1;
    viewer.lastSeen = DEMO_AT + ticks * demoTiming.tickMs;
    event.points = Number(viewer.points); event.pointsDelta = delta; event.level = Number(viewer.level);
    if (event.kind === 'chat') { totals.chats += 1; viewer.totalChats = Number(viewer.totalChats) + 1; }
    if (event.kind === 'gift') { totals.giftEvents += 1; totals.gifts += event.giftDetails?.count ?? 0; totals.diamonds += units; viewer.totalCoins = Number(viewer.totalCoins) + units; }
    if (event.kind === 'like') {
      totals.likeEvents += 1; totals.likes += units; viewer.totalLikes = Number(viewer.totalLikes) + units;
      const previous = sessionLikes.get(event.author) ?? 0;
      event.likeUserTotal = previous + units; event.likeViewerKey = String(viewer.userId); sessionLikes.set(event.author, event.likeUserTotal);
      data.total = totals.likes; data.aggregation = { user: { previous, total: event.likeUserTotal } };
    }
    if (type === 'tiktok.join') totals.joins += 1;
    if (type === 'tiktok.follow') totals.follows += 1;
    if (type === 'tiktok.share') { totals.shares += 1; viewer.totalShares = Number(viewer.totalShares) + 1; }
    (state.feedJournal ??= []).push({ cursor: ticks, event: { ...event } }); if (state.feedJournal.length > 60) state.feedJournal.shift();
    wire.emitTopic('live.ui-event', { event, cursor: ticks, sequence: ticks });
    wire.emitTopic('points.changed', { uniqueId: event.author, delta, totalPoints: event.points, level: event.level });
    wire.emitTopic('ui.points.snapshot', { viewers: board() });
    wire.emitTopic('room.stats', { viewers: state.leaderboard.length, totalUsers: state.leaderboard.length, topViewers: [...state.leaderboard].sort((left, right) => Number(right.totalCoins) - Number(left.totalCoins)).map((user, index) => ({ rank: index + 1, score: user.totalCoins, delta: 0, uniqueId: user.uniqueId, nickname: user.nickname, userId: user.userId })) });
    wire.emitTopic('live.likes-ranking', { creatorId: 'demo_creator', roomId: 'demo-room', leaders: [...sessionLikes].sort((left, right) => right[1] - left[1]).flatMap(([uniqueId, score], index) => {
      const user = state.leaderboard.find((user) => user.uniqueId === uniqueId);
      return user ? [{ rank: index + 1, score, uniqueId, nickname: user.nickname, userId: user.userId }] : [];
    }) });
    const envelope: AutomationEvent = { id: event.msgId ?? '', type, timestamp: Number(viewer.lastSeen), data, user: { uniqueId: event.author, nickname: event.nickname ?? '', secUid: `demo-${event.author}`, userId: String(viewer.userId), avatarUrl: null, isSubscriber: event.isSubscriber ?? null, isModerator: event.isModerator ?? null }, points: { delta, total: event.points, level: event.level }, creator: { uniqueId: 'demo_creator', roomId: 'demo-room' } };
    for (const trigger of snapshot.events) {
      const now = DEMO_AT + ticks * demoTiming.tickMs;
      if (!trigger.enabled || !automationTriggerMatches(trigger.trigger, envelope.type) || !matchesAllFilters(trigger.filters, envelope) || now - (cooldowns.get(trigger.id) ?? 0) < trigger.cooldownMs) continue;
      cooldowns.set(trigger.id, now);
      const ids = trigger.runMode === 'random' ? trigger.actionIds.slice(ticks % Math.max(1, trigger.actionIds.length), ticks % Math.max(1, trigger.actionIds.length) + 1) : trigger.actionIds;
      for (const id of ids) { const action = snapshot.actions.find((a) => a.id === id && a.enabled); if (action) wire.emitTopic('automation.run.completed', { run: runAction(action, trigger.id, false, envelope) }); }
    }
    return true;
  }
  return { ...wire, state, step, get paused() { return paused; }, setPaused(value: boolean) { paused = value; }, tick() { return !paused && step(); }, simulateError(value: boolean) { logError = value; },
    setConnectionExample(kind: ConnectionCase, message = '') { connectionExample = { kind, message }; },
    diagnostics: () => ({ ...wire.diagnostics(), ticks, paused, disposed, calls: state.calls.length, events: state.feedJournal?.length ?? 0, runs: state.automationRuns.length, relay: relaySession?.stats() ?? null }),
    wasSuccessful(method: string) { return committed.has(method); },
    pluginInstalled() { return snapshot.plugins.some((plugin) => plugin.installed); },
    dispose() { disposed = true; closeRelaySession(); paused = true; wire.transport.detach(); committed.clear(); versions.clear(); cooldowns.clear(); sessionLikes.clear(); state.calls = []; state.feedJournal = []; state.automationRuns = []; },
  };
}
