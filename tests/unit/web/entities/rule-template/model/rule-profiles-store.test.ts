import { nativeDefinitionHost } from '@/entities/automation/testing/native-definition-fixture.ts';
import { expect, test } from 'vitest';
import type { LiveAction } from '../../../../../../src/automation/behavior/types.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { useRuleProfilesStore } from '../../../../../../src/web/entities/rule-template/model/rule-profiles-store.ts';
import { libraryJournal } from '../../../../../../src/web/entities/rule-template/model/library-journal.ts';
import { ACTION_TYPE, ERROR_CODE, EVENT_KIND, LIBRARY_OPERATION, RPC, defined } from '../../../../../shared/index.ts';
import { liveEvent } from '../../../../support/automation.ts';
import { createAutomationHost } from '../../../../support/automation-host.ts';

/** The profile sidecar of one empty profile `id`, active. */
const profileState = (id: string): Record<string, string> => ({
  [RPC.behaviorProfilesPacks]: JSON.stringify([{ id, name: id.toUpperCase(), description: '', eventIds: [], actionIds: [] }]),
  [RPC.behaviorProfilesActive]: id,
});
const action = (id: string, name = id): LiveAction => ({
  schemaVersion: 2,
  id,
  name,
  enabled: false,
  typeId: ACTION_TYPE.coreLog,
  config: {},
});

test('a delayed owned save keeps the profile captured when the save began', async () => {
  // Arrange: profile A lists an event with the same ID; action ownership must remain kind-scoped.
  const host = createAutomationHost({
    source: { events: [liveEvent({ id: 'same', name: 'Event in A', trigger: EVENT_KIND.tiktokChat, cooldownScope: 'user' })] },
    appState: {
      [RPC.behaviorProfilesPacks]: JSON.stringify([
        { id: 'a', name: 'A', description: '', eventIds: ['same'], actionIds: [] },
        { id: 'b', name: 'B', description: '', eventIds: [], actionIds: [] },
      ]),
      [RPC.behaviorProfilesActive]: 'a',
    },
  });
  let finish!: () => void;
  const pending = new Promise<void>((resolve) => { finish = resolve; });
  const { client, calls } = createFakeControlClient(nativeDefinitionHost((method, params, options) => {
    const reply = host.handle(method, params, options);
    return method === RPC.automationCreate ? pending.then(() => reply) : reply;
  }).handle);
  const harness = createStoreHarness(client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  const saving = profiles.saveAction(action('same', 'New action in A'), { create: true, revision: '0', host: automation.sourceHost });
  await expect(profiles.switchProfile('b')).rejects.toMatchObject({ code: ERROR_CODE.commandPending });
  finish();
  const saved = await saving;

  expect(saved.revision).toBe('1');
  expect(libraryJournal(client).draft.value).toBeNull();
  expect(calls.find((call) => call.method === RPC.automationLibraryEnqueue)?.params?.mutation).toMatchObject({
    operation: LIBRARY_OPERATION.saveRecord,
    kind: 'action',
    profileId: 'a',
  });
  expect(profiles.activeId).toBe('a');
  expect(profiles.packs.find((pack) => pack.id === 'a')?.actionIds).toEqual(['same']);
  expect(profiles.packs.find((pack) => pack.id === 'b')?.actionIds).toEqual([]);
  automation.dispose();
});

test('a rejected owned save does not write the record separately', async () => {
  // Arrange: the library command is the only write path, so rejecting it must not leave a saved definition behind.
  const host = createAutomationHost({ appState: profileState('a') });
  const native = nativeDefinitionHost(host.handle);
  const { client, calls } = createFakeControlClient((method, params, options) => {
    if (method === RPC.automationLibraryEnqueue) throw new Error('owned save offline');
    return native.handle(method, params, options);
  });
  const harness = createStoreHarness(client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  await expect(profiles.saveAction(action('saved'), { create: true, revision: '0', host: automation.sourceHost })).rejects.toThrow('owned save offline');

  expect(host.writes.filter((method) => method === RPC.automationCreate)).toHaveLength(0);
  expect(calls.filter((call) => call.method === RPC.automationDefinitionSubmit)).toHaveLength(0);
  expect(host.source.actions).toEqual([]);
  automation.dispose();
});

test('an owned delete uses one library mutation and removes membership with the record', async () => {
  // Arrange: A owns the deleted action; a saved event references it and must be cascaded in the same host transition.
  const owned = action('owned-delete', 'Owned delete');
  const keep = action('keep-delete', 'Keep delete');
  const survivor = liveEvent({
    id: 'survivor-delete',
    name: 'Survivor',
    trigger: EVENT_KIND.tiktokChat,
    actionIds: ['owned-delete', 'keep-delete'],
  });
  const host = createAutomationHost({
    source: { actions: [owned, keep], events: [survivor] },
    appState: profileState('a'),
  });
  host.appState[RPC.behaviorProfilesPacks] = JSON.stringify([
    { id: 'a', name: 'A', description: '', eventIds: ['survivor-delete'], actionIds: ['owned-delete'] },
  ]);
  const fake = createFakeControlClient(nativeDefinitionHost(host.handle).handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  await profiles.deleteAction('owned-delete', '1', automation.sourceHost);

  expect(fake.calls.filter((call) => call.method === RPC.automationDefinitionSubmit)).toHaveLength(0);
  expect(fake.calls.find((call) => call.method === RPC.automationLibraryEnqueue)?.params?.mutation).toMatchObject({
    operation: LIBRARY_OPERATION.deleteRecord,
    kind: 'action',
    id: 'owned-delete',
  });
  expect(host.source.actions.some((record) => record.id === 'owned-delete')).toBe(false);
  expect(host.source.events.find((record) => record.id === 'survivor-delete')?.actionIds).toEqual(['keep-delete']);
  expect(profiles.packs.find((pack) => pack.id === 'a')?.actionIds).toEqual([]);
  expect(profiles.packs.find((pack) => pack.id === 'a')?.eventIds).toEqual(['survivor-delete']);
  automation.dispose();
});

test('the owned-save acknowledgement keeps the submitted record immutable', async () => {
  const host = createAutomationHost({ appState: profileState('a') });
  const fake = createFakeControlClient(nativeDefinitionHost(host.handle).handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();
  const draft = action('fresh-action', 'Known saved action');

  const saving = profiles.saveAction(draft, { create: true, revision: '0', host: automation.sourceHost });
  draft.name = 'Newer unsaved name';
  const result = await saving;

  expect(result.revision).toBe('1');
  expect(result.record?.name).toBe('Known saved action');
  expect(host.source.actions[0]?.name).toBe('Known saved action');
  expect(profiles.packs[0]?.actionIds).toEqual(['fresh-action']);
  expect(libraryJournal(fake.client).draft.value).toBeNull();
  automation.dispose();
});

test('updating an owned record preserves its owner instead of following the active profile', async () => {
  // Arrange: the record starts in A, while B is the active runtime profile.
  const existing = action('owned', 'Owned before');
  const host = createAutomationHost({
    source: { actions: [existing] },
    appState: {
      [RPC.behaviorProfilesPacks]: JSON.stringify([
        { id: 'a', name: 'A', description: '', eventIds: [], actionIds: ['owned'] },
        { id: 'b', name: 'B', description: '', eventIds: [], actionIds: [] },
      ]),
      [RPC.behaviorProfilesActive]: 'b',
    },
  });
  const fake = createFakeControlClient(nativeDefinitionHost(host.handle).handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  const result = await profiles.saveAction(
    { ...existing, name: 'Owned after' },
    { create: false, revision: '1', host: automation.sourceHost },
  );

  expect(result.revision).toBe('2');
  expect(host.writes).toContain(RPC.automationUpdate);
  expect(profiles.packs.find((pack) => pack.id === 'a')?.actionIds).toEqual(['owned']);
  expect(profiles.packs.find((pack) => pack.id === 'b')?.actionIds).toEqual([]);
  expect(fake.calls.find((call) => call.method === RPC.automationLibraryEnqueue)?.params?.mutation).toMatchObject({
    operation: LIBRARY_OPERATION.saveRecord,
    profileId: 'a',
  });
  automation.dispose();
});

test.each([false, true])('64-character profile name collisions terminate with distinct bounded IDs (persistence=%s)', async (persistence) => {
  // Arrange: an existing profile uses the longest allowed ID and name, 64 characters long
  const longest = 'a'.repeat(64);
  const host = createAutomationHost({
    appState: {
      [RPC.behaviorProfilesPacks]: JSON.stringify([{ id: longest, name: longest, description: '', eventIds: [], actionIds: [] }]),
      [RPC.behaviorProfilesActive]: longest,
    },
    persistence,
  });
  const native = nativeDefinitionHost((method, params, options) => {
    if (method === RPC.appStateSet && persistence) throw new Error('No persistent legacy write');
    return host.handle(method, params, options);
  });
  const fake = createFakeControlClient(native.handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();
  expect(profiles.loading).toBe(false);
  // Assert: without persistence the library journal stays idle and never reads a snapshot
  if (!persistence) {
    expect(libraryJournal(fake.client).snapshot.value).toBeNull();
    expect(fake.calls.some((call) => call.method === RPC.automationLibrarySnapshot)).toBe(false);
  }
  // Act: create two more profiles from the same name, so each new ID must avoid the IDs already taken
  for (let i = 0; i < 2; ++i) {
    const creating = profiles.createProfile(longest);
    if (persistence) await libraryJournal(fake.client).confirm();
    await creating;
  }
  // Assert: all three IDs are distinct and within 64 characters, with collisions resolved by suffixes
  const ids = profiles.packs.map((pack) => pack.id);
  expect(ids).toHaveLength(3);
  expect(new Set(ids).size).toBe(3);
  expect(ids.every((id) => id.length <= 64)).toBe(true);
  expect(ids).toContain(longest);
  expect(ids).toContain(`${'a'.repeat(62)}-2`);
  expect(ids).toContain(`${'a'.repeat(62)}-3`);
  // Assert: only a host without persistence writes profile state through app-state keys
  expect(fake.calls.some((call) => call.method === RPC.appStateSet)).toBe(!persistence);
  automation.dispose();
});

test.each([false, true])('renaming a profile keeps its id and membership (persistence=%s)', async (persistence) => {
  // Arrange: profile A owns one action; the rename must not touch records.
  const owned = action('rename-owned', 'Rename owned');
  const host = createAutomationHost({
    source: { actions: [owned] },
    appState: {
      [RPC.behaviorProfilesPacks]: JSON.stringify([
        { id: 'a', name: 'Before', description: '', eventIds: [], actionIds: ['rename-owned'] },
      ]),
      [RPC.behaviorProfilesActive]: 'a',
    },
    persistence,
  });
  const fake = createFakeControlClient(nativeDefinitionHost(host.handle).handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  const renaming = profiles.renameProfile('a', '  After  ');
  if (persistence) await libraryJournal(fake.client).confirm();
  await renaming;

  expect(profiles.packs.find((pack) => pack.id === 'a')?.name).toBe('After');
  expect(profiles.packs.find((pack) => pack.id === 'a')?.actionIds).toEqual(['rename-owned']);
  if (persistence) {
    expect(fake.calls.find((call) => call.method === RPC.automationLibraryEnqueue)?.params?.mutation).toMatchObject({
      operation: LIBRARY_OPERATION.renameProfile,
      id: 'a',
      name: 'After',
    });
  }
  automation.dispose();
});

test('duplicating a profile copies its records under fresh ids into a new copy profile', async () => {
  // Arrange: A owns one event with one owned action.
  const owned = action('dup-action', 'Dup action');
  const event = liveEvent({
    id: 'dup-event',
    name: 'Dup event',
    trigger: EVENT_KIND.tiktokChat,
    actionIds: ['dup-action'],
  });
  const host = createAutomationHost({
    source: { actions: [owned], events: [event] },
    appState: {
      [RPC.behaviorProfilesPacks]: JSON.stringify([
        { id: 'a', name: 'Original', description: '', eventIds: ['dup-event'], actionIds: ['dup-action'] },
      ]),
      [RPC.behaviorProfilesActive]: 'a',
    },
  });
  const fake = createFakeControlClient(nativeDefinitionHost(host.handle).handle);
  const harness = createStoreHarness(fake.client);
  const automation = harness.use(() => useAutomationStore());
  const profiles = harness.use(() => useRuleProfilesStore());
  await automation.refresh();
  await profiles.loadProfiles();

  const duplicating = profiles.duplicateProfile('a');
  await libraryJournal(fake.client).confirm();
  await duplicating;

  const mutation = defined(
    fake.calls.find((call) => call.method === RPC.automationLibraryEnqueue)?.params?.mutation,
    'import mutation',
  );
  expect(mutation).toMatchObject({
    operation: LIBRARY_OPERATION.importProfile,
    profile: { id: 'a-copy' },
    entries: [{ event: { name: 'Dup event' } }],
  });
  // The copy must reference none of the original record ids: export+import
  // rebuilds every record under a fresh id.
  const text = JSON.stringify(mutation);
  expect(text).not.toContain('dup-event');
  expect(text).not.toContain('dup-action');
  automation.dispose();
});
