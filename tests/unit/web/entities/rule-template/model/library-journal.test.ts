import { describe, expect, test, vi } from 'vitest';
import type { LiveAction, LiveEvent } from '../../../../../../src/automation/behavior/types.ts';
import { ControlCallError, type ResourceVersion } from '@/shared/api/control-client.ts';
import { createFakeControlClient } from '@/shared/lib/testing/fake-control-client.ts';
import { nativeDefinitionHost } from '@/entities/automation/testing/native-definition-fixture.ts';
import { definitionJournal } from '@/entities/automation/model/definition-journal.ts';
import { libraryJournal } from '../../../../../../src/web/entities/rule-template/model/library-journal.ts';
import {
  libraryCommandHash,
  parseLibrarySnapshot,
  parseLibraryState,
  parseLibrarySubmission,
  type LibraryMutation,
} from '../../../../../../src/web/entities/rule-template/model/library-contracts.ts';
import { libraryPreview } from '../../../../../../src/web/entities/rule-template/model/library-preview.ts';
import { useRuleProfiles } from '../../../../../../src/web/entities/rule-template/model/rule-profiles-state.ts';
import { useRuleTemplates } from '../../../../../../src/web/entities/rule-template/model/rule-templates-state.ts';
import { applyRuleTemplate, parseRuleTemplate } from '../../../../../../src/web/entities/rule-template/lib/rule-templates.ts';
import { ACTION_TYPE, ERROR_CODE, EVENT_KIND, FIXTURE_ID, LIBRARY_OPERATION, RPC, TOPIC, defined } from '../../../../../shared/index.ts';
import { createAutomationHost } from '../../../../support/automation-host.ts';
import { isRecord } from '../../../../support/json.ts';

interface RawSubmission {
  state: unknown;
  acknowledgement: { resourceVersions: ResourceVersion[] };
}
const isRawSubmission = (value: unknown): value is RawSubmission =>
  isRecord(value) && isRecord(value['acknowledgement']) && Array.isArray(value['acknowledgement']['resourceVersions']);

const action = (id = 'old-action'): LiveAction => ({
  schemaVersion: 2,
  id,
  name: id,
  enabled: false,
  typeId: ACTION_TYPE.coreLog,
  config: { message: 'private-source' },
});
const event = (id = 'old-event', actionIds = ['old-action']): LiveEvent => ({
  schemaVersion: 1,
  id,
  name: id,
  enabled: false,
  trigger: EVENT_KIND.tiktokChat,
  filters: [],
  actionIds,
  cooldownMs: 0,
  cooldownScope: 'global',
  runMode: 'all',
});
function fixture() {
  const host = createAutomationHost({ source: { actions: [action()], events: [event()] } });
  const native = nativeDefinitionHost(host.handle);
  native.library.setCatalog({
    packs: [
      { id: 'a', name: 'Profile A', description: '', eventIds: ['old-event'], actionIds: ['old-action'] },
      { id: 'b', name: 'Profile B', description: '', eventIds: [], actionIds: [] },
    ],
    activeId: 'a',
    templates: [],
  });
  const fake = createFakeControlClient(native.handle);
  native.library.onCommandEvent((command) => fake.emitTopic(TOPIC.automationLibraryCommand, { command }));
  const journal = libraryJournal(fake.client);
  return { ...fake, native, source: host.source, journal, writes: host.writes, revisions: host.revisions };
}
async function apply(f: ReturnType<typeof fixture>, mutation: LibraryMutation) {
  const context = await f.journal.refreshSnapshot();
  const pending = f.journal.request(mutation, context);
  await f.journal.confirm();
  await pending;
}

test('manual template application reviews and preserves enabled values through confirmation', async () => {
  const parsed = parseRuleTemplate({ templateVersion: 1, id: 'manual-enabled', title: 'Manual',
    actions: [{ name: 'Log', typeId: ACTION_TYPE.coreLog, config: { message: 'hello' } }], event: { name: 'Chat', trigger: EVENT_KIND.tiktokChat } });
  if (!parsed.ok) throw new Error(parsed.errors.join(', '));
  const entry = applyRuleTemplate(parsed.template, {});
  expect(defined(entry.actions[0]).enabled).toBe(true);
  expect(entry.event.enabled).toBe(true);
  const f = fixture();
  const context = await f.journal.refreshSnapshot();
  const pending = f.journal.request({ operation: LIBRARY_OPERATION.applyTemplate, entry, profileId: 'a' }, context);
  expect(f.source.actions.some((row) => row.id === defined(entry.actions[0]).id)).toBe(false);
  expect(libraryPreview(context, defined(f.journal.draft.value).mutation).every((row) => row.after?.enabled)).toBe(true);
  await f.journal.confirm();
  await pending;
  const saved = await f.journal.refreshSnapshot();
  expect(saved.definitions.actions.find((row) => row.id === defined(entry.actions[0]).id)?.enabled).toBe(true);
  expect(saved.definitions.events.find((row) => row.id === entry.event.id)?.enabled).toBe(true);
});

test('creating a profile applies directly because it has no hidden record effects', async () => {
  const f = fixture();
  const context = await f.journal.refreshSnapshot();
  await f.journal.request(
    { operation: LIBRARY_OPERATION.createProfile, id: 'direct-profile', name: 'Direct', description: '' },
    context,
  );
  expect(f.journal.draft.value).toBeNull();
  expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
  expect(f.journal.snapshot.value?.catalog.packs.some((pack) => pack.id === 'direct-profile')).toBe(true);
});

test('a switch between empty profiles applies directly without opening review', async () => {
  const f = fixture();
  f.source.actions.splice(0);
  f.source.events.splice(0);
  f.native.library.setCatalog({
    packs: [
      { id: 'a', name: 'Profile A', description: '', eventIds: [], actionIds: [] },
      { id: 'b', name: 'Profile B', description: '', eventIds: [], actionIds: [] },
    ],
    activeId: 'a',
    templates: [],
  });
  const context = await f.journal.refreshSnapshot();
  await f.journal.request({ operation: 'switch-profile', id: 'b' }, context);
  expect(f.journal.draft.value).toBeNull();
  expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
  expect(f.journal.snapshot.value?.catalog.activeId).toBe('b');
});

test('a profile switch with no activation changes applies directly without opening review', async () => {
  const f = fixture();
  const context = await f.journal.refreshSnapshot();
  await f.journal.request({ operation: 'switch-profile', id: 'b' }, context);
  expect(f.journal.draft.value).toBeNull();
  expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
  expect(f.journal.snapshot.value?.catalog.activeId).toBe('b');
  expect(f.source.actions[0]?.enabled).toBe(false);
  expect(f.source.events[0]?.enabled).toBe(false);
});

test('a profile switch that changes activation still waits for owner review', async () => {
  const f = fixture();
  defined(f.source.actions[0]).enabled = true;
  const context = await f.journal.refreshSnapshot();
  const pending = f.journal.request({ operation: 'switch-profile', id: 'b' }, context);
  expect(f.journal.draft.value?.mutation.operation).toBe('switch-profile');
  expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(0);
  await f.journal.confirm();
  await pending;
  expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
  expect(f.source.actions[0]?.enabled).toBe(false);
});

test('a known library commit keeps its review busy until a new coherent snapshot is available', async () => {
  const f = fixture();
  let hold = false;
  let release!: () => void;
  const transport = createFakeControlClient(async (method, params, options) => {
    const response = await f.native.handle(method, params, options);
    if (hold && method === RPC.automationLibrarySnapshot) return new Promise<unknown>((resolve) => { release = () => resolve(response); });
    return response;
  });
  const journal = libraryJournal(transport.client);
  const context = await journal.refreshSnapshot();
  let finished = false;
  const entry = {
    actions: [action('after-write-action')],
    event: event('after-write-event', ['after-write-action']),
  };
  const pending = journal.request(
    { operation: LIBRARY_OPERATION.applyTemplate, profileId: 'b', entry },
    context,
  ).then(() => { finished = true; });
  hold = true;
  const confirming = journal.confirm();
  await vi.waitFor(() => expect(release).toBeTypeOf('function'));
  expect(journal.busy.value).toBe(true);
  expect(journal.draft.value?.busy).toBe(true);
  expect(finished).toBe(false);
  expect(journal.snapshot.value?.definitions.actions.some((row) => row.id === 'after-write-action')).toBe(false);
  await expect(
    journal.request({ operation: LIBRARY_OPERATION.createProfile, id: 'too-early', name: 'Too early', description: '' }),
  ).rejects.toMatchObject({ code: ERROR_CODE.commandPending });
  release();
  await confirming;
  await pending;
  expect(finished).toBe(true);
  expect(journal.busy.value).toBe(false);
  expect(journal.draft.value).toBeNull();
  expect(journal.snapshot.value?.definitions.actions.some((row) => row.id === 'after-write-action')).toBe(true);
});

describe('atomic Owner library transition gateway', () => {
  test('all ten user operations use one native submission each and never write persistent app-state keys', async () => {
    // Arrange: profile A owns one action and one event while B is empty, so operations have records to move
    const f = fixture();
    // Act: each of the ten user operations is one reviewed change, applied in order on the same host
    await apply(f, { operation: LIBRARY_OPERATION.createProfile, id: 'c', name: 'Profile C', description: '' });
    await apply(f, { operation: 'switch-profile', id: 'b' });
    expect(f.source.actions[0]?.enabled).toBe(false);
    await apply(f, {
      operation: LIBRARY_OPERATION.applyTemplate,
      profileId: 'b',
      entry: { actions: [action(FIXTURE_ID.actFrozen)], event: event('evt-frozen', [FIXTURE_ID.actFrozen]) },
    });
    await apply(f, {
      operation: 'import-profile',
      profile: { id: 'a', name: 'Replacement A', description: '' },
      entries: [{ actions: [action('act-import')], event: event('evt-import', ['act-import']) }],
    });
    expect(f.source.actions.some((row) => row.id === 'old-action')).toBe(true);
    expect(f.journal.snapshot.value?.catalog.packs.find((pack) => pack.id === 'a')?.actionIds).toEqual(['act-import']);
    await apply(f, {
      operation: LIBRARY_OPERATION.saveRecord,
      kind: 'action',
      record: action('act-saved'),
      profileId: 'c',
    });
    await apply(f, { operation: LIBRARY_OPERATION.deleteRecord, kind: 'action', id: 'act-saved' });
    expect(f.source.actions.some((row) => row.id === 'act-saved')).toBe(false);
    expect(f.journal.snapshot.value?.catalog.packs.find((pack) => pack.id === 'c')?.actionIds).toEqual([]);
    await apply(f, { operation: LIBRARY_OPERATION.assignRecord, kind: 'action', id: 'old-action', profileId: 'c' });
    const template = {
      templateVersion: 1 as const,
      id: 'custom-template',
      title: { default: 'Saved template' },
      description: { default: '' },
      icon: 'plugin',
      actions: [{ name: 'Log', enabled: false, typeId: ACTION_TYPE.coreLog, config: {} }],
      event: {
        name: 'Chat',
        enabled: false,
        trigger: EVENT_KIND.tiktokChat,
        filters: [],
        cooldownMs: 0,
        cooldownScope: 'global' as const,
        runMode: 'all' as const,
      },
    };
    await apply(f, { operation: LIBRARY_OPERATION.importTemplates, templates: [template] });
    await apply(f, { operation: 'delete-template', id: template.id });
    await apply(f, { operation: 'delete-profile', id: 'b' });
    // Assert: exactly ten library submissions were sent, one per operation, with no retries
    expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(10);
    // Assert: no operation writes app-state keys or calls the legacy per-record commands directly
    expect(f.calls.some((call) => call.method === RPC.appStateSet || /^automation\.(create|delete|set_enablement)$/.test(call.method))).toBe(false);
    // Assert: the host journal records all ten outcomes and the library advances to revision 10
    expect(f.journal.state.value?.recent).toHaveLength(10);
    expect(f.journal.snapshot.value?.revision).toBe('10');
  });

  test('lost reply retains the original graph IDs and candidate; reload/recovery never installs source or resends', async () => {
    const f = fixture();
    const storing = vi.spyOn(Storage.prototype, 'setItem');
    const candidate: LibraryMutation = {
      operation: LIBRARY_OPERATION.applyTemplate,
      profileId: 'b',
      entry: { actions: [action('act-original')], event: event('evt-original', ['act-original']) },
    };
    try {
      const context = await f.journal.refreshSnapshot();
      const pending = f.journal.request(candidate, context).catch((failure: unknown) => failure);
      defined(candidate.entry.actions[0]).name = 'Newer local input';
      candidate.entry.event.id = 'evt-later';
      f.native.library.loseNextReply();
      await f.journal.confirm();
      expect(f.journal.draft.value?.mutation).toMatchObject({ entry: { event: { id: 'evt-original' }, actions: [{ name: 'act-original' }] } });
      expect(f.journal.draft.value?.submitted).toBe(true);
      await vi.waitFor(() => expect(f.native.library.state().recent[0]?.outcome).toBe('succeeded'));
      await f.journal.fetchState();
      expect(f.journal.state.value?.recent[0]?.outcome).toBe('succeeded');
      await f.journal.confirm();
      await f.journal.resolve();
      await f.journal.readForReview();
      expect(f.journal.draft.value?.context).toBeDefined();
      expect(f.journal.comparison.value?.definitions.events.some((row) => row.id === 'evt-original')).toBe(true);
      const reloaded = libraryJournal(createFakeControlClient(f.native.handle).client);
      await reloaded.refresh();
      expect(reloaded.snapshot.value).toBeNull();
      expect(reloaded.state.value?.recent[0]?.intent.commandId).toBe(f.journal.state.value?.recent[0]?.intent.commandId);
      expect(f.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
      expect(storing).not.toHaveBeenCalled();
      expect(JSON.stringify(reloaded.state.value)).not.toContain('private-source');
      f.journal.dismiss();
      expect(await pending).toMatchObject({ code: 'unconfirmed' });
    } finally { storing.mockRestore(); }
  });

  test('a new definition invalidates the global switch fence without changing active profile or enablement', async () => {
    const f = fixture();
    defined(f.source.actions[0]).enabled = true;
    const context = await f.journal.refreshSnapshot();
    const pending = f.journal.request({ operation: 'switch-profile', id: 'b' }, context).catch((failure: unknown) => failure);
    f.source.actions.push(action('phantom'));
    f.revisions.set('action:phantom', '1');
    await f.journal.confirm();
    expect(f.journal.draft.value?.error).toContain(ERROR_CODE.revisionConflict);
    expect(f.native.library.state().recent[0]?.outcome).toBe('rejected');
    expect(f.writes).toEqual([]);
    expect(f.journal.draft.value?.context.definitionDigest).toBe(context.definitionDigest);
    f.journal.dismiss();
    await pending;
  });

  test('a fresh late acknowledgement cannot discard a newer graph name typed while its original reply is held', async () => {
    const f = fixture();
    let release!: () => void;
    let committed!: () => void;
    const hold = new Promise<void>((resolve) => { release = resolve; });
    const ready = new Promise<void>((resolve) => { committed = resolve; });
    const transport = createFakeControlClient(async (method, params, options) => {
      const result = await f.native.handle(method, params, options);
      if (method === RPC.automationLibraryEnqueue) {
        committed();
        await hold;
      }
      return result;
    });
    const journal = libraryJournal(transport.client);
    const context = await journal.refreshSnapshot();
    const pending = journal.request(
      {
        operation: LIBRARY_OPERATION.applyTemplate,
        profileId: 'b',
        entry: { actions: [action(FIXTURE_ID.actFrozen)], event: event('evt-frozen', [FIXTURE_ID.actFrozen]) },
      },
      context,
    );
    const writing = journal.confirm();
    await ready;
    journal.renameRecord('event', 'evt-frozen', 'Newer name while saving');
    release();
    await writing;
    await pending;
    expect(f.source.events.find((row) => row.id === 'evt-frozen')?.name).toBe('evt-frozen');
    expect(journal.draft.value?.mutation).toMatchObject({ entry: { event: { id: 'evt-frozen', name: 'Newer name while saving' } } });
    expect(journal.draft.value).toMatchObject({ submitted: true, busy: false, reviewRequired: true });
    await journal.confirm();
    expect(transport.calls.filter((call) => call.method === RPC.automationLibraryEnqueue)).toHaveLength(1);
    journal.dismiss();
  });

  test('unsafe source and missing reviewed context fail before requests; native failures never fall back', async () => {
    const f = fixture();
    await expect(
      f.journal.request(
        {
          operation: LIBRARY_OPERATION.applyTemplate,
          profileId: 'a',
          entry: { actions: [{ ...action(), config: { integer: 9007199254740992 } }], event: event() },
        },
        null,
      ),
    ).rejects.toMatchObject({ code: ERROR_CODE.capabilityUnavailable });
    const context = await f.journal.refreshSnapshot();
    f.calls.length = 0;
    await expect(
      f.journal.submit(
        {
          operation: LIBRARY_OPERATION.applyTemplate,
          profileId: 'a',
          entry: { actions: [{ ...action(), config: { integer: 9007199254740992 } }], event: event() },
        },
        context,
      ),
    ).rejects.toMatchObject({ code: 'unsafe_source' });
    expect(f.calls).toHaveLength(0);
    const unknown = createFakeControlClient(() => { throw new ControlCallError(ERROR_CODE.methodNotFound, 'Unavailable'); });
    await expect(libraryJournal(unknown.client).submit({ operation: 'switch-profile', id: 'a' }, context)).rejects.toMatchObject({
      code: ERROR_CODE.methodNotFound,
    });
    expect(unknown.calls.some((call) => call.method === RPC.automationSetEnablement || call.method === RPC.appStateSet)).toBe(false);
  });

  test('definition writes cannot proceed through a pending library intent on the same original client', async () => {
    const f = fixture();
    await apply(f, { operation: LIBRARY_OPERATION.createProfile, id: 'c', name: 'C', description: '' });
    const stored = f.native.library.state();
    f.native.library.setState({ ...stored, pending: { ...defined(stored.recent[0]).intent, commandId: `owner-library-${'f'.repeat(32)}` } });
    await expect(
      definitionJournal(f.client).submit(
        { operation: 'update', kind: 'action', id: 'old-action', expectedRevision: '1', record: action() },
        { hostId: FIXTURE_ID.hostA, hostInstanceId: FIXTURE_ID.instanceA },
      ),
    ).rejects.toMatchObject({ code: ERROR_CODE.commandPending });
    expect(f.calls.some((call) => call.method === RPC.automationDefinitionSubmit)).toBe(false);
  });
});

describe('native exact scoped history fixture', () => {
  test('projects history, reviews exact generations, and resets one record kind only', async () => {
    // Arrange: profile A is reviewed before a new action and an event edit are written
    const f = fixture();
    const context = await f.journal.refreshSnapshot();
    const generation = defined(context.profileGenerations['a']);
    const scope = { hostId: context.hostId, profileId: 'a', profileGeneration: generation };
    await f.journal.reviewScope(scope);
    // Act: create one action and edit one event after the review point
    await apply(f, {
      operation: LIBRARY_OPERATION.saveRecord,
      kind: 'action',
      record: action('act-scoped'),
      profileId: 'a',
    });
    await apply(f, {
      operation: LIBRARY_OPERATION.saveRecord,
      kind: 'event',
      record: { ...event('evt-scoped', []), name: 'Changed scoped event' },
      profileId: 'a',
    });
    const page = await f.journal.history({ ...scope, limit: 20 });
    // Assert: the two profile writes are projected before reset, newest first
    expect(page.items.map((row) => row.operation)).toEqual(['record-create', 'record-create']);
    expect(page.items.map((row) => row.recordKind)).toEqual(['event', 'action']);
    // Act: reset only actions in the same exact generation
    await apply(f, {
      operation: LIBRARY_OPERATION.resetProfile,
      profileId: 'a',
      profileGeneration: generation,
      kind: 'action',
    });
    // Assert: the post-review action creation is reversed while the event edit remains
    expect(f.source.actions.some((row) => row.id === 'act-scoped')).toBe(false);
    expect(f.source.events.find((row) => row.id === 'evt-scoped')?.name).toBe('Changed scoped event');
    const after = await f.journal.history({ ...scope, limit: 20 });
    expect(after.items.filter((row) => row.parentOperation === LIBRARY_OPERATION.resetProfile).map((row) => row.recordKind)).toEqual(['action']);
  });

  test('projects one ownership transfer into both source and destination scopes', async () => {
    const f = fixture();
    const context = await f.journal.refreshSnapshot();
    const generation = defined(context.profileGenerations['a']);
    await apply(f, {
      operation: LIBRARY_OPERATION.assignRecord,
      kind: 'action',
      id: 'old-action',
      profileId: 'b',
    });
    const source = await f.journal.history({ hostId: context.hostId, profileId: 'a', profileGeneration: generation, limit: 10 });
    const destinationGeneration = defined(context.profileGenerations['b']);
    const destination = await f.journal.history({ hostId: context.hostId, profileId: 'b', profileGeneration: destinationGeneration, limit: 10 });
    expect(source.items.map((row) => row.operation)).toEqual(['record-transfer']);
    expect(destination.items.map((row) => row.operation)).toEqual(['record-transfer']);
    expect(source.items[0]?.commandId).toBe(destination.items[0]?.commandId);
    expect(source.items[0]?.beforeOwnerProfileId).toBe('a');
    expect(source.items[0]?.afterOwnerProfileId).toBe('b');
  });

  test('recreated profiles reject stale generations and accept the new generation', async () => {
    const f = fixture();
    const context = await f.journal.refreshSnapshot();
    await apply(f, { operation: LIBRARY_OPERATION.createProfile, id: 'c', name: 'C', description: '' });
    await apply(f, { operation: 'delete-profile', id: 'c' });
    await apply(f, { operation: LIBRARY_OPERATION.createProfile, id: 'c', name: 'C again', description: '' });
    const snapshot = await f.journal.refreshSnapshot();
    const generation = defined(snapshot.profileGenerations['c']);
    expect(generation).toBe(2);
    await expect(
      f.journal.history({ hostId: context.hostId, profileId: 'c', profileGeneration: 1, limit: 10 }),
    ).rejects.toMatchObject({ code: 'stale_profile_generation' });
    const page = await f.journal.history({ hostId: context.hostId, profileId: 'c', profileGeneration: generation, limit: 10 });
    expect(page.items).toEqual([]);
  });


  test('refuses a reset whose inverse action deletion would cascade into another profile', async () => {
    const f = fixture();
    const context = await f.journal.refreshSnapshot();
    const generation = defined(context.profileGenerations['a']);
    await apply(f, {
      operation: LIBRARY_OPERATION.saveRecord,
      kind: 'action',
      record: action('act-shared-reset'),
      profileId: 'a',
    });
    await apply(f, {
      operation: LIBRARY_OPERATION.saveRecord,
      kind: 'event',
      record: event('evt-foreign-reset', ['act-shared-reset']),
      profileId: 'b',
    });
    const reset = {
      operation: LIBRARY_OPERATION.resetProfile,
      profileId: 'a',
      profileGeneration: generation,
    } satisfies LibraryMutation;
    await expect(f.journal.submit(reset, await f.journal.refreshSnapshot())).rejects.toMatchObject({ code: 'invalid_params' });
    expect(f.source.actions.some((row) => row.id === 'act-shared-reset')).toBe(true);
    expect(f.source.events.find((row) => row.id === 'evt-foreign-reset')?.actionIds).toEqual(['act-shared-reset']);
  });
});


test('library metadata is closed, precise and bound to the fresh original receipt', async () => {
  const f = fixture();
  const context = await f.journal.refreshSnapshot();
  expect(() => parseLibrarySnapshot({ ...context, source: {} })).toThrow();
  expect(() => parseLibrarySnapshot({ ...context, revision: 9007199254740992 })).toThrow();
  const mutation = { operation: LIBRARY_OPERATION.createProfile, id: 'c', name: 'C', description: '' };
  const raw = await f.native.library.handle(RPC.automationLibrarySubmit, {
    mutation,
    expectedRevision: context.revision,
    definitionDigest: context.definitionDigest,
    hostId: context.hostId,
    hostInstanceId: context.hostInstanceId,
  });
  if (!isRawSubmission(raw)) throw new Error('expected a library submission reply');
  expect(parseLibrarySubmission(raw, mutation, context).acknowledgement).not.toBeNull();
  expect(() => parseLibraryState({ ...f.native.library.state(), source: 'private' })).toThrow();
  expect(() => parseLibrarySubmission(raw, { ...mutation, id: 'other' }, context)).toThrow();
  expect(() => parseLibrarySubmission(raw, { ...mutation, name: 'Changed captured body' }, context)).toThrow();
  expect(() =>
    parseLibrarySnapshot({
      ...context,
      definitions: { ...context.definitions, actions: [{ ...context.definitions.actions[0], config: { message: 'tampered snapshot' } }] },
    }),
  ).toThrow();
  expect(() =>
    parseLibrarySubmission(
      {
        ...raw,
        acknowledgement: {
          ...raw.acknowledgement,
          resourceVersions: [...raw.acknowledgement.resourceVersions, raw.acknowledgement.resourceVersions[0]],
        },
      },
      mutation,
      context,
    ),
  ).toThrow();
});

test('profile deletion review includes external events whose action references change', async () => {
  const f = fixture();
  f.source.events.push(event('external', ['old-action']));
  f.revisions.set('event:external', '1');
  const preview = libraryPreview(await f.journal.refreshSnapshot(), { operation: 'delete-profile', id: 'a' });
  expect(preview.find((row) => row.name === 'external')).toMatchObject({ before: { actionIds: ['old-action'] }, after: { actionIds: [] } });
});

test('same-target membership acknowledgements bind kind and profile and reject altered final versions', async () => {
  const f = fixture();
  const context = await f.journal.refreshSnapshot();
  const mutation = { operation: LIBRARY_OPERATION.assignRecord, kind: 'action' as const, id: 'old-action', profileId: 'b' };
  const raw = await f.native.library.handle(RPC.automationLibrarySubmit, {
    mutation,
    expectedRevision: context.revision,
    definitionDigest: context.definitionDigest,
    hostId: context.hostId,
    hostInstanceId: context.hostInstanceId,
  });
  if (!isRawSubmission(raw)) throw new Error('expected a library submission reply');
  expect(parseLibrarySubmission(raw, mutation, context).acknowledgement).not.toBeNull();
  expect(() => parseLibrarySubmission(raw, { ...mutation, kind: 'event' }, context)).toThrow();
  expect(() => parseLibrarySubmission(raw, { ...mutation, profileId: 'a' }, context)).toThrow();
  expect(() =>
    parseLibrarySubmission(
      {
        ...raw,
        acknowledgement: {
          ...raw.acknowledgement,
          resourceVersions: raw.acknowledgement.resourceVersions.map((v) => ({ ...v, revision: '2' })),
        },
      },
      mutation,
      context,
    ),
  ).toThrow();
});

test('legacy profile/template helpers cannot write when persistence is unknown or enabled', async () => {
  const fake = createFakeControlClient(() => { throw new Error('No persistent legacy fallback'); });
  await expect(useRuleProfiles(fake.client).createPack('Profile')).rejects.toMatchObject({ code: ERROR_CODE.capabilityUnavailable });
  await expect(useRuleProfiles(fake.client, () => true).createPack('Profile')).rejects.toMatchObject({ code: ERROR_CODE.capabilityUnavailable });
  await useRuleTemplates(fake.client).deleteCustom('example');
  expect(fake.calls).toHaveLength(0);
});

test('legacy Unicode record IDs use scalar ordering in snapshot definitions and version associations', async () => {
  const f = fixture();
  f.source.actions = [action('\u{10000}'), action('\uE000')];
  f.revisions.set('action:\u{10000}', '1');
  f.revisions.set('action:\uE000', '1');
  const snapshot = await f.native.library.readSnapshot();
  expect(snapshot.resourceVersions.filter((version) => version.scope === 'action').map((version) => version.id)).toEqual(['\uE000', '\u{10000}']);
  expect(parseLibrarySnapshot(snapshot).definitions.actions.map((record) => record.id)).toEqual(['\u{10000}', '\uE000']);
  const wrongOrder = structuredClone(snapshot);
  [wrongOrder.resourceVersions[0], wrongOrder.resourceVersions[1]] = [defined(wrongOrder.resourceVersions[1]), defined(wrongOrder.resourceVersions[0])];
  expect(() => parseLibrarySnapshot(wrongOrder)).toThrow();
  const mutation: LibraryMutation = {
    operation: LIBRARY_OPERATION.applyTemplate,
    profileId: 'a',
    entry: { actions: [action('act-new')], event: event('evt-new', ['act-new']) },
  };
  expect(libraryCommandHash(mutation, snapshot)).not.toBe(libraryCommandHash({ ...mutation, additionalEntries: [], templates: [] }, snapshot));
});
