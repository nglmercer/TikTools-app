import { describe, expect, it, vi } from 'vitest';
import type { LiveEvent } from '../../../../../../src/automation/behavior/types.ts';
import type { SectionSnapshot } from '@/entities/cloud-sync/lib/snapshot-store.ts';
import { liveEvent } from '../../../../support/automation.ts';
import { createAutomationHost } from '../../../../support/automation-host.ts';
import { propertyOf } from '../../../../support/json.ts';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { nativeDefinitionHost } from '@/entities/automation/testing/native-definition-fixture.ts';
import { libraryJournal } from '@/entities/rule-template/model/library-journal.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';
import { useAutomationSyncAdapters } from '@/features/manage-automations/model/use-automation-sync-adapter.ts';
import { createAutomationSyncAdapter, type AutomationSyncDeps } from '../../../../../../src/web/features/manage-automations/model/automation-sync-adapter.ts';
import { ControlCallError } from '@/shared/api/control-client.ts';
import { ERROR_CODE, FIXTURE_ID, RPC, defined } from '../../../../../shared/index.ts';
import type {
  LibraryHistoryEntry,
  LibraryHistoryPage,
  LibraryHistoryQuery,
  LibraryMutation,
  LibraryProfileReview,
  LibrarySnapshot,
} from '@/entities/rule-template/model/library-contracts.ts';
import type { AutomationRecord } from '@/entities/automation/model/record-versions.ts';

const event = (id: string, name: string, enabled = true): LiveEvent => liveEvent({ id, name, enabled, trigger: 'chat' });

function setup(initial: LiveEvent[], loaded = true) {
  let records = initial;
  const stored = new Map<string, SectionSnapshot>();
  const deps = {
    kind: 'event' as const,
    records: () => records,
    loaded: () => loaded,
    read: vi.fn(async (_kind: 'event' | 'action', id: string) => ({
      record: records.find((record) => record.id === id) ?? null,
      revision: '3',
      host: null,
    })),
    save: vi.fn(async () => {}),
    remove: vi.fn(async () => {}),
    t: (key: string) => key,
    snapshots: {
      read: (scope: string) => stored.get(scope) ?? null,
      write: (scope: string, snapshot: SectionSnapshot) => void stored.set(scope, snapshot),
    },
  };
  return { adapter: createAutomationSyncAdapter(deps), deps, set: (next: LiveEvent[]) => { records = next; }, stored };
}

function librarySnapshot(events: LiveEvent[]): LibrarySnapshot {
  return {
    hostId: FIXTURE_ID.hostA,
    hostInstanceId: FIXTURE_ID.instanceA,
    revision: '7',
    definitionDigest: 'a'.repeat(64),
    profileGenerations: { default: 1, stage: 2 },
    catalog: {
      packs: [{ id: 'stage', name: 'Stage', description: '', eventIds: events.map((entry) => entry.id), actionIds: [] }],
      activeId: 'stage',
      templates: [],
    },
    definitions: {
      actions: [],
      events,
      plugins: [],
      actionTypes: [],
      translations: {},
    },
    resourceVersions: events.map((entry) => ({ kind: 'automation', scope: 'event', id: entry.id, revision: '3' })),
  };
}

function historyRow(input: {
  historyId: string;
  commandId?: string;
  parentOperation?: LibraryHistoryEntry['parentOperation'];
  operation?: LibraryHistoryEntry['operation'];
  profileId?: string;
  profileGeneration?: number;
  recordId?: string;
  before?: AutomationRecord;
  after?: AutomationRecord;
  beforeOwner?: string | null;
  afterOwner?: string | null;
}): LibraryHistoryEntry {
  const commandId = input.commandId ?? `owner-library-${'a'.repeat(32)}`;
  return {
    historyId: input.historyId,
    hostId: FIXTURE_ID.hostA,
    commandId,
    libraryRevision: input.historyId,
    groupId: commandId,
    parentOperation: input.parentOperation ?? 'save-record',
    operation: input.operation ?? 'record-update',
    profileId: input.profileId ?? 'stage',
    profileGeneration: input.profileGeneration ?? 2,
    recordKind: 'event',
    recordId: input.recordId ?? 'event-a',
    recordRevision: input.historyId,
    beforeOwnerProfileId: input.beforeOwner === undefined ? 'stage' : input.beforeOwner,
    afterOwnerProfileId: input.afterOwner === undefined ? 'stage' : input.afterOwner,
    beforePayloadState: input.before === undefined ? 'none' : 'full',
    ...(input.before === undefined ? {} : { before: input.before, beforeDigest: 'a'.repeat(64) }),
    afterPayloadState: input.after === undefined ? 'none' : 'full',
    ...(input.after === undefined ? {} : { after: input.after, afterDigest: 'b'.repeat(64) }),
    createdAt: 1_000 + Number(input.historyId),
  };
}

function exactSetup(
  rows: LibraryHistoryEntry[],
  records: LiveEvent[] = [event('event-a', 'Current')],
  ownerProfileId?: () => string | undefined,
) {
  const snapshot = librarySnapshot(records);
  const reviewed = new Map<string, string>();
  const resets: LibraryMutation[] = [];
  const reviews: LibraryProfileReview[] = [];
  const history = async (input: LibraryHistoryQuery): Promise<LibraryHistoryPage> => {
    const scoped = rows
      .filter((row) => row.profileId === input.profileId && row.profileGeneration === input.profileGeneration)
      .sort((left, right) => Number(right.historyId) - Number(left.historyId));
    const start = input.before ? scoped.findIndex((row) => row.historyId === input.before) + 1 : 0;
    const items = scoped.slice(start, start + input.limit);
    const last = items.at(-1);
    return {
      hostId: input.hostId,
      profileId: input.profileId,
      profileGeneration: input.profileGeneration,
      reviewedHistoryId: reviewed.get(input.profileId) ?? '0',
      items,
      ...(items.length === input.limit && last ? { nextBefore: last.historyId } : {}),
      truncated: false,
    };
  };
  const scoped: NonNullable<AutomationSyncDeps['scoped']> = {
    snapshot: () => snapshot,
    usesLibrary: () => true,
    supported: () => true,
    history: vi.fn(history),
    review: vi.fn(async (input: LibraryProfileReview) => {
      reviews.push(input);
      reviewed.set(input.profileId, '99');
      return { ...input, reviewedHistoryId: '99', updatedAt: 2_000 };
    }),
    reset: vi.fn(async (mutation: Extract<LibraryMutation, { operation: 'reset-profile' }>) => {
      resets.push(mutation);
    }),
  };
  let current = records;
  const stored = new Map<string, SectionSnapshot>();
  const deps: AutomationSyncDeps = {
    kind: 'event',
    records: () => current,
    loaded: () => true,
    read: vi.fn(async () => ({ record: null, revision: '3', host: null })),
    save: vi.fn(async () => {}),
    remove: vi.fn(async () => {}),
    t: (key: string) => key,
    scoped,
    snapshots: {
      read: (scope: string) => stored.get(scope) ?? null,
      write: (scope: string, snapshot: SectionSnapshot) => void stored.set(scope, snapshot),
    },
    ...(ownerProfileId ? { ownerProfileId } : {}),
  };
  return {
    adapter: createAutomationSyncAdapter(deps),
    snapshot,
    resets,
    reviews,
    scoped,
    stored,
    set: (next: LiveEvent[]) => { current = next; },
  };
}


function nativeExactAdapter() {
  const host = createAutomationHost({ source: { actions: [], events: [] } });
  const native = nativeDefinitionHost(host.handle);
  native.library.setCatalog({
    packs: [{ id: 'stage', name: 'Stage', description: '', eventIds: [], actionIds: [] }],
    activeId: 'default',
    templates: [],
  });
  const transport = createFakeControlClient(native.handle);
  const journal = libraryJournal(transport.client);
  const reset = async (mutation: Extract<LibraryMutation, { operation: 'reset-profile' }>): Promise<void> => {
    const context = journal.snapshot.value;
    if (!context) throw new ControlCallError(ERROR_CODE.capabilityUnavailable, 'Read the current library before resetting a profile.');
    await journal.submit(mutation, context);
    await journal.refreshSnapshot();
  };
  const adapter = createAutomationSyncAdapter({
    kind: 'event',
    records: () => host.source.events,
    loaded: () => true,
    read: async () => ({ record: null, revision: '1', host: null }),
    save: async () => {},
    remove: async () => {},
    t: (key: string) => key,
    scoped: {
      snapshot: () => journal.snapshot.value,
      usesLibrary: () => true,
      supported: () => true,
      refreshSnapshot: () => journal.refreshSnapshot(),
      history: (input) => journal.history(input),
      review: (input) => journal.reviewScope(input),
      reset,
    },
  });
  return { adapter, host, journal };
}

describe('automation sync adapter compatibility fallback', () => {
  it('keeps reset and review unavailable without exact scoped host history', () => {
    const { adapter } = setup([]);
    expect(adapter.capabilities).toMatchObject({
      reset: false,
      markReviewed: false,
      push: false,
      fetch: false,
      sync: false,
      force: false,
      history: false,
      merge: false,
    });
    expect(adapter.requiresCloud).toBe(false);
    expect(adapter.scope.id).toBe('events');
  });

  it('starts a scoped compatibility snapshot the first time and reports no changes', async () => {
    const { adapter, stored } = setup([event('a', 'A')]);
    expect(await adapter.list()).toEqual([]);
    expect(Object.keys(defined(stored.get('automation-event.memory-host.default.compatibility')))).toEqual(['a']);
  });

  it('does not treat a host that has not delivered its definitions as deleting everything', async () => {
    const { adapter, stored } = setup([], false);
    expect(await adapter.list()).toEqual([]);
    expect(stored.size).toBe(0);
  });

  it('lists scoped modified, added and deleted records against the compatibility snapshot', async () => {
    const { adapter, set } = setup([event('a', 'A'), event('b', 'B')]);
    await adapter.list();
    set([event('a', 'A renamed'), event('c', 'C')]);
    const changes = await adapter.list();
    expect(changes.map((change) => [change.id, change.status, change.side])).toEqual([
      ['default/a', 'modified', 'local'],
      ['default/c', 'added', 'local'],
      ['default/b', 'deleted', 'local'],
    ]);
    const modified = defined(changes[0]);
    expect(propertyOf(modified.before, 'name')).toBe('A');
    expect(propertyOf(modified.after, 'name')).toBe('A renamed');
  });
});

describe('automation sync adapter exact scoped history', () => {
  it('lists net unreviewed rows with their owning profile and exact scoped id', async () => {
    const before = event('event-a', 'Before');
    const after = event('event-a', 'Current');
    const { adapter } = exactSetup([historyRow({ historyId: '3', before, after })]);
    const changes = await adapter.list();
    expect(adapter.capabilities.reset).toBe(true);
    expect(adapter.capabilities.markReviewed).toBe(true);
    expect(adapter.capabilities.history).toBe(true);
    expect(changes.map((change) => [change.id, change.status, change.device])).toEqual([
      ['stage/event-a', 'modified', 'Stage'],
    ]);
    expect(propertyOf(defined(changes[0]).before, 'name')).toBe('Before');
    expect(propertyOf(defined(changes[0]).after, 'name')).toBe('Current');
  });

  it('resets one record through its captured exact host profile generation', async () => {
    const before = event('event-a', 'Before');
    const after = event('event-a', 'Current');
    const { adapter, resets } = exactSetup([historyRow({ historyId: '3', before, after })]);
    const changes = await adapter.list();
    await defined(adapter.reset)(defined(changes[0]).id);
    expect(resets).toEqual([{
      operation: 'reset-profile',
      profileId: 'stage',
      profileGeneration: 2,
      kind: 'event',
      recordId: 'event-a',
    }]);
  });

  it('resets all displayed records of this kind without crossing into another kind', async () => {
    const before = event('event-a', 'Before');
    const after = event('event-a', 'Current');
    const { adapter, resets } = exactSetup([historyRow({ historyId: '3', before, after })]);
    await adapter.list();
    await defined(adapter.resetAll)();
    expect(resets).toEqual([{ operation: 'reset-profile', profileId: 'stage', profileGeneration: 2, kind: 'event' }]);
  });

  it('marks exactly the represented profile generations as reviewed', async () => {
    const before = event('event-a', 'Before');
    const after = event('event-a', 'Current');
    const { adapter, reviews } = exactSetup([historyRow({ historyId: '3', before, after })]);
    await adapter.list();
    await defined(adapter.markReviewed)();
    expect(reviews).toEqual([{ hostId: FIXTURE_ID.hostA, profileId: 'stage', profileGeneration: 2 }]);
  });

  it('groups rows by command and collapses both transfer scopes into one transfer element', async () => {
    const record = event('event-a', 'Current');
    const transfer = {
      historyId: '3',
      parentOperation: 'assign-record' as const,
      operation: 'record-transfer' as const,
      before: record,
      after: record,
      beforeOwner: 'default',
      afterOwner: 'stage',
    };
    const rows = [
      historyRow({ ...transfer, profileId: 'default', profileGeneration: 1 }),
      historyRow({ ...transfer, historyId: '4', profileId: 'stage', profileGeneration: 2 }),
    ];
    const { adapter } = exactSetup(rows);
    await adapter.list();
    const history = await defined(adapter.history)();
    expect(history).toHaveLength(1);
    expect(defined(history[0]).changes).toHaveLength(1);
    expect(defined(history[0]).title).toBe('libraryRecovery.assign-record');
    expect(defined(defined(history[0]).changes[0]).device).toBe('syncChanges.automationTransferShort');
  });

  it('scopes list, reset and review to the owning profile selected in the automation UI', async () => {
    let selected = 'default';
    const rows = [
      historyRow({
        historyId: '3', profileId: 'default', profileGeneration: 1, recordId: 'event-default',
        before: event('event-default', 'Before default'), after: event('event-default', 'Default'),
        beforeOwner: 'default', afterOwner: 'default',
      }),
      historyRow({
        historyId: '4', profileId: 'stage', profileGeneration: 2, recordId: 'event-stage',
        before: event('event-stage', 'Before stage'), after: event('event-stage', 'Stage'),
      }),
    ];
    const { adapter, resets, reviews } = exactSetup(rows, [event('event-default', 'Default'), event('event-stage', 'Stage')], () => selected);
    expect((await adapter.list()).map((change) => change.id)).toEqual(['default/event-default']);
    selected = 'stage';
    expect((await adapter.list()).map((change) => change.id)).toEqual(['stage/event-stage']);
    await defined(adapter.resetAll)();
    expect(resets).toEqual([{ operation: 'reset-profile', profileId: 'stage', profileGeneration: 2, kind: 'event' }]);
    await defined(adapter.markReviewed)();
    expect(reviews).toEqual([{ hostId: FIXTURE_ID.hostA, profileId: 'stage', profileGeneration: 2 }]);
  });


  it('falls back read-only when the host has no exact scoped history method', async () => {
    const { adapter, scoped, stored } = exactSetup([historyRow({ historyId: '3' })]);
    vi.mocked(scoped.history).mockRejectedValueOnce(new ControlCallError(ERROR_CODE.methodNotFound, 'missing'));
    expect(adapter.capabilities.reset).toBe(false);
    expect(await adapter.list()).toEqual([]);
    expect(adapter.capabilities.reset).toBe(false);
    expect(adapter.capabilities.markReviewed).toBe(false);
    expect(adapter.capabilities.history).toBe(false);
    expect(stored.has('automation-event.host-a.default.1')).toBe(true);
    expect(stored.has('automation-event.host-a.stage.2')).toBe(true);
  });


  it('resets a post-review creation through the real native fixture protocol', async () => {
    const { adapter, host, journal } = nativeExactAdapter();
    const context = await journal.refreshSnapshot();
    const generation = defined(context.profileGenerations['stage']);
    await journal.reviewScope({ hostId: context.hostId, profileId: 'stage', profileGeneration: generation });
    const record = event('event-native', 'Native current');
    await journal.submit({ operation: 'save-record', kind: 'event', record, profileId: 'stage' }, context);
    await journal.refreshSnapshot();
    const changes = await adapter.list();
    expect(changes.map((change) => [change.id, change.status])).toEqual([['stage/event-native', 'added']]);
    await defined(adapter.reset)(defined(changes[0]).id);
    expect(host.source.events.some((row) => row.id === 'event-native')).toBe(false);
    expect(await adapter.list()).toEqual([]);
  });


  it('groups all record rows of one profile switch command into one history operation', async () => {
    const commandId = `owner-library-${'c'.repeat(32)}`;
    const rows = [
      historyRow({
        historyId: '3', commandId, parentOperation: 'switch-profile', recordId: 'event-a',
        before: event('event-a', 'A'), after: event('event-a', 'A'),
      }),
      historyRow({
        historyId: '4', commandId, parentOperation: 'switch-profile', recordId: 'event-b',
        before: event('event-b', 'B off'), after: event('event-b', 'B on'),
      }),
    ];
    const { adapter } = exactSetup(rows);
    await adapter.list();
    const history = await defined(adapter.history)();
    expect(history).toHaveLength(1);
    expect(defined(history[0]).title).toBe('libraryRecovery.switch-profile');
    expect(defined(history[0]).changes).toHaveLength(2);
  });


  it('refuses reset or review when the library advanced after the listed scope', async () => {
    const before = event('event-a', 'Before');
    const after = event('event-a', 'Current');
    const { adapter, snapshot, resets, reviews } = exactSetup([historyRow({ historyId: '3', before, after })]);
    const changes = await adapter.list();
    snapshot.revision = '8';
    await expect(defined(adapter.reset)(defined(changes[0]).id)).rejects.toMatchObject({ code: ERROR_CODE.revisionConflict });
    await expect(defined(adapter.markReviewed)()).rejects.toMatchObject({ code: ERROR_CODE.revisionConflict });
    expect(resets).toEqual([]);
    expect(reviews).toEqual([]);
  });


  it('production wiring routes reset through the owner library review', async () => {
    const host = createAutomationHost({ source: { actions: [], events: [] } });
    const native = nativeDefinitionHost(host.handle);
    native.library.setCatalog({
      packs: [{ id: 'stage', name: 'Stage', description: '', eventIds: [], actionIds: [] }],
      activeId: 'default',
      templates: [],
    });
    const transport = createFakeControlClient(native.handle);
    const harness = createStoreHarness(transport.client);
    const automation = harness.use(() => useAutomationStore());
    await automation.refresh();
    const adapters = harness.use(() => useAutomationSyncAdapters(() => 'stage'));
    const journal = libraryJournal(transport.client);
    const context = await journal.refreshSnapshot();
    const generation = defined(context.profileGenerations['stage']);
    await journal.reviewScope({ hostId: context.hostId, profileId: 'stage', profileGeneration: generation });
    await journal.submit({ operation: 'save-record', kind: 'event', record: event('event-wired', 'Wired'), profileId: 'stage' }, context);
    await journal.refreshSnapshot();
    const before = transport.calls.filter((call) => call.method === RPC.automationLibraryEnqueue).length;
    const changes = await adapters.event.list();
    const pending = defined(adapters.event.reset)(defined(changes[0]).id);
    expect(journal.draft.value?.mutation.operation).toBe('reset-profile');
    expect(transport.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(before);
    await journal.confirm();
    await pending;
    expect(host.source.events.some((row) => row.id === 'event-wired')).toBe(false);
    expect(transport.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(before + 1);
    expect(journal.draft.value).toBeNull();
  });

});
