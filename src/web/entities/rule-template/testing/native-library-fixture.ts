import type { BehaviorSnapshot } from '../../../../automation/behavior/types.ts';
import type { AutomationKind, AutomationRecord } from '@/entities/automation/model/record-versions.ts';
import { ControlCallError, type ControlCallOptions, type ResourceVersion, type RpcParams } from '@/shared/api/control-client.ts';
import type { LibraryCatalog, LibraryCommandStatus, LibraryHistoryEntry, LibraryHistoryPage, LibraryHistoryQuery, LibraryIntent, LibraryMutation, LibraryProfileReview, LibraryProfileReviewState, LibrarySnapshot, LibraryState } from '../model/library-contracts.ts';
import { object } from '@/entities/automation/model/definition-contracts.ts';
import { libraryOperations, libraryTarget, libraryDigest, libraryDefinitionDigest, libraryCommandHash } from '../model/library-contracts.ts';
import { scalarCompare } from '@/shared/lib/canonical-json.ts';

const copy = <T>(value: T): T => structuredClone(value);
const isBehaviorSnapshot = (value: unknown): value is BehaviorSnapshot => object(value) && Array.isArray(value.actions) && Array.isArray(value.events);
const isLibraryMutation = (value: unknown): value is LibraryMutation =>
  object(value) && libraryOperations.some((operation) => operation === value.operation);
const stateText = (reply: unknown, key: string): string | undefined => {
  const entries = object(reply) ? reply.state : undefined;
  const value = object(entries) ? entries[key] : undefined;
  return typeof value === 'string' ? value : undefined;
};
export const fixtureDigest = libraryDigest;
export function nativeLibraryHost(business: (method: string, params?: RpcParams, options?: ControlCallOptions) => unknown,
  host: () => { hostId: string; hostInstanceId: string } = () => ({ hostId: 'host-a', hostInstanceId: 'instance-a' })) {
  let state: LibraryState = { ...host(), pending: null, recent: [] };
  let publishCommand: (command: LibraryCommandStatus) => void = () => {};
  let catalog: LibraryCatalog | null = null; let revision = '0'; let serial = 0; let loseReply = false;
  const generations = new Map<string, { generation: number; deleted: boolean }>([['default', { generation: 1, deleted: false }]]);
  const historyRows: LibraryHistoryEntry[] = [];
  const watermarks = new Map<string, string>();
  let historySerial = 0;

  function activateGeneration(profileId: string): void {
    if (profileId === 'default') return;
    const current = generations.get(profileId);
    if (!current) generations.set(profileId, { generation: 1, deleted: false });
    else if (current.deleted) generations.set(profileId, { generation: current.generation + 1, deleted: false });
  }
  function deleteGeneration(profileId: string): void {
    const current = generations.get(profileId);
    if (current) generations.set(profileId, { ...current, deleted: true });
  }
  function liveGeneration(profileId: string): number | null {
    if (profileId === 'default') return 1;
    const current = generations.get(profileId);
    return current && !current.deleted ? current.generation : null;
  }
  function generationMap(cat: LibraryCatalog): Record<string, number> {
    const out: Record<string, number> = { default: 1 };
    for (const pack of cat.packs) {
      activateGeneration(pack.id);
      const generation = liveGeneration(pack.id);
      if (generation !== null) out[pack.id] = generation;
    }
    return out;
  }
  function watermarkKey(input: LibraryProfileReview): string {
    return `${input.hostId}\0${input.profileId}\0${input.profileGeneration}`;
  }
  function checkScope(input: LibraryProfileReview): void {
    if (input.hostId !== host().hostId) throw new ControlCallError('host_restarted', 'Owner host identity changed');
    const generation = liveGeneration(input.profileId);
    if (generation === null) throw new ControlCallError('not_found', 'automation profile does not exist');
    if (generation !== input.profileGeneration) throw new ControlCallError('stale_profile_generation', 'profile was deleted or recreated');
  }
  function ownerMap(cat: LibraryCatalog): Map<string, string> {
    const owners = new Map<string, string>();
    for (const pack of cat.packs) {
      for (const id of pack.actionIds) owners.set(`action:${id}`, pack.id);
      for (const id of pack.eventIds) owners.set(`event:${id}`, pack.id);
    }
    return owners;
  }
  function recordMap(snapshot: LibrarySnapshot): Map<string, { kind: AutomationKind; id: string; record: AutomationRecord }> {
    const records = new Map<string, { kind: AutomationKind; id: string; record: AutomationRecord }>();
    for (const record of snapshot.definitions.actions) records.set(`action:${record.id}`, { kind: 'action', id: record.id, record });
    for (const record of snapshot.definitions.events) records.set(`event:${record.id}`, { kind: 'event', id: record.id, record });
    return records;
  }
  function transferMembership(cat: LibraryCatalog, kind: AutomationKind, id: string, profileId: string): void {
    const key = kind === 'event' ? 'eventIds' : 'actionIds';
    cat.packs = cat.packs.map((pack) => ({
      ...pack,
      [key]: [...pack[key].filter((member) => member !== id), ...(pack.id === profileId ? [id] : [])],
    }));
  }
  function projectHistory(
    beforeSnapshot: LibrarySnapshot,
    beforeCatalog: LibraryCatalog,
    afterSnapshot: LibrarySnapshot,
    afterCatalog: LibraryCatalog,
    intent: LibraryIntent,
  ): void {
    const beforeRecords = recordMap(beforeSnapshot);
    const afterRecords = recordMap(afterSnapshot);
    const beforeOwners = ownerMap(beforeCatalog);
    const afterOwners = ownerMap(afterCatalog);
    const keys = new Set([...beforeRecords.keys(), ...afterRecords.keys()]);
    for (const key of [...keys].sort()) {
      const before = beforeRecords.get(key);
      const after = afterRecords.get(key);
      const kind = before?.kind ?? after?.kind;
      const id = before?.id ?? after?.id;
      if (!kind || !id) continue;
      const beforeOwner = before ? beforeOwners.get(key) ?? 'default' : null;
      const afterOwner = after ? afterOwners.get(key) ?? 'default' : null;
      const samePayload = libraryDigest(before?.record ?? null) === libraryDigest(after?.record ?? null);
      if (samePayload && beforeOwner === afterOwner) continue;
      const operation = !before ? 'record-create' : !after ? 'record-delete' : beforeOwner !== afterOwner ? 'record-transfer' : 'record-update';
      const scopes = new Set(operation === 'record-transfer' ? [beforeOwner, afterOwner] : [afterOwner ?? beforeOwner]);
      const version = afterSnapshot.resourceVersions.find((entry) => entry.scope === kind && entry.id === id)?.revision ??
        beforeSnapshot.resourceVersions.find((entry) => entry.scope === kind && entry.id === id)?.revision ?? revision;
      for (const profileId of scopes) {
        if (!profileId) continue;
        historyRows.push({
          historyId: String(++historySerial),
          hostId: host().hostId,
          commandId: intent.commandId,
          libraryRevision: revision,
          groupId: intent.commandId,
          parentOperation: intent.operation,
          operation,
          profileId,
          profileGeneration: liveGeneration(profileId) ?? 1,
          recordKind: kind,
          recordId: id,
          recordRevision: version,
          beforeOwnerProfileId: beforeOwner,
          afterOwnerProfileId: afterOwner,
          beforePayloadState: before ? 'full' : 'none',
          ...(before ? { before: copy(before.record), beforeDigest: libraryDigest(before.record) } : {}),
          afterPayloadState: after ? 'full' : 'none',
          ...(after ? { after: copy(after.record), afterDigest: libraryDigest(after.record) } : {}),
          actorPrincipalId: 'local-owner',
          actorSessionId: 'local-owner',
          createdAt: Date.now(),
        });
      }
    }
  }
  interface FixtureResetTarget {
    kind: AutomationKind;
    id: string;
    beforeRecord: AutomationRecord | null;
    beforeOwner: string | null;
    lastAfterOwner: string | null;
    lastHistoryId: number;
  }
  function resetTargets(input: LibraryProfileReview, filterKind?: AutomationKind, filterId?: string): FixtureResetTarget[] {
    const watermark = Number(watermarks.get(watermarkKey(input)) ?? '0');
    interface Accumulation {
      beforeRecord: AutomationRecord | null;
      beforeDigest?: string;
      beforeOwner: string | null;
      afterRecord: AutomationRecord | null;
      afterDigest?: string;
      afterOwner: string | null;
      lastHistoryId: number;
    }
    const accumulated = new Map<string, Accumulation>();
    const rows = historyRows
      .filter((row) => row.hostId === input.hostId && row.profileId === input.profileId &&
        row.profileGeneration === input.profileGeneration && Number(row.historyId) > watermark &&
        (!filterKind || row.recordKind === filterKind) && (!filterId || row.recordId === filterId))
      .sort((left, right) => Number(left.historyId) - Number(right.historyId));
    for (const row of rows) {
      const key = `${row.recordKind}:${row.recordId}`;
      const current = accumulated.get(key) ?? {
        beforeRecord: row.before ?? null,
        ...(row.beforeDigest ? { beforeDigest: row.beforeDigest } : {}),
        beforeOwner: row.beforeOwnerProfileId,
        afterRecord: null,
        afterOwner: null,
        lastHistoryId: 0,
      };
      current.afterRecord = row.after ?? null;
      if (row.afterDigest) current.afterDigest = row.afterDigest;
      else delete current.afterDigest;
      current.afterOwner = row.afterOwnerProfileId;
      current.lastHistoryId = Number(row.historyId);
      accumulated.set(key, current);
    }
    const out: FixtureResetTarget[] = [];
    for (const [key, row] of accumulated) {
      const split = key.indexOf(':');
      const kind = key.slice(0, split);
      const id = key.slice(split + 1);
      if (kind !== 'action' && kind !== 'event') continue;
      const changed = (row.beforeRecord === null) !== (row.afterRecord === null) ||
        row.beforeOwner !== row.afterOwner || row.beforeDigest !== row.afterDigest;
      if (!changed) continue;
      out.push({
        kind,
        id,
        beforeRecord: row.beforeRecord,
        beforeOwner: row.beforeOwner,
        lastAfterOwner: row.afterOwner,
        lastHistoryId: row.lastHistoryId,
      });
    }
    return out;
  }

  async function readSnapshot(): Promise<LibrarySnapshot> {
    let resourceVersions: ResourceVersion[] = [];
    const reply = await business('automation.snapshot', {}, { onMetadata: (meta) => { resourceVersions = copy(meta?.resourceVersions ?? []); } });
    if (!isBehaviorSnapshot(reply)) throw new Error('Library fixture expected an automation snapshot');
    const definitions = reply;
    if (catalog === null) {
      let result: unknown;
      try { result = await business('app.state.get', { keys: ['behavior.profiles.packs', 'behavior.profiles.active', 'behavior.templates.custom'] }); } catch { /* old opt-in business fixtures have no catalog */ }
      catalog = { packs: JSON.parse(stateText(result, 'behavior.profiles.packs') ?? '[]'), activeId: stateText(result, 'behavior.profiles.active') ?? 'default', templates: JSON.parse(stateText(result, 'behavior.templates.custom') ?? '[]') };
    }
    resourceVersions.sort((a, b) => scalarCompare(a.scope, b.scope) || scalarCompare(a.id, b.id));
    return copy({ ...host(), revision, definitionDigest: libraryDefinitionDigest(definitions, resourceVersions),
      profileGenerations: generationMap(catalog), catalog, definitions, resourceVersions });
  }
  async function handle(method: string, params?: RpcParams): Promise<unknown> {
    state = { ...state, ...host() };
    if (method === 'automation.library.get' || method === 'automation.library.resolve') return copy(state);
    if (method === 'automation.library.snapshot') return readSnapshot();
    if (method === 'automation.library.review_unknown') {
      if (state.pending && state.pending.commandId === params?.commandId && params?.acknowledgeUnknown === true) {
        state.recent.unshift({ intent: state.pending, outcome: 'reviewed-unknown', receipt: null, errorCode: null, recordedAt: 2 }); state.pending = null;
      }
      return copy(state);
    }
    if (method === 'automation.library.history') {
      if (!object(params) || typeof params.hostId !== 'string' || typeof params.profileId !== 'string' ||
          typeof params.profileGeneration !== 'number' || typeof params.limit !== 'number' ||
          (params.before !== undefined && typeof params.before !== 'string')) {
        throw new ControlCallError('invalid_params', 'Invalid scoped history query');
      }
      const input: LibraryHistoryQuery = {
        hostId: params.hostId,
        profileId: params.profileId,
        profileGeneration: params.profileGeneration,
        ...(typeof params.before === 'string' ? { before: params.before } : {}),
        limit: params.limit,
      };
      checkScope(input);
      const before = input.before ? Number(input.before) : Number.MAX_SAFE_INTEGER;
      const rows = historyRows
        .filter((row) => row.hostId === input.hostId && row.profileId === input.profileId &&
          row.profileGeneration === input.profileGeneration && Number(row.historyId) < before)
        .sort((left, right) => Number(right.historyId) - Number(left.historyId));
      const items = rows.slice(0, input.limit);
      const last = items.at(-1);
      const page: LibraryHistoryPage = {
        hostId: input.hostId,
        profileId: input.profileId,
        profileGeneration: input.profileGeneration,
        reviewedHistoryId: watermarks.get(watermarkKey(input)) ?? '0',
        items: copy(items),
        ...(rows.length > items.length && last ? { nextBefore: last.historyId } : {}),
        truncated: false,
      };
      return page;
    }
    if (method === 'automation.library.review_scope') {
      if (!object(params) || typeof params.hostId !== 'string' || typeof params.profileId !== 'string' || typeof params.profileGeneration !== 'number') {
        throw new ControlCallError('invalid_params', 'Invalid scoped review');
      }
      const input: LibraryProfileReview = { hostId: params.hostId, profileId: params.profileId, profileGeneration: params.profileGeneration };
      checkScope(input);
      const reviewed = historyRows.reduce((maximum, row) =>
        row.hostId === input.hostId && row.profileId === input.profileId && row.profileGeneration === input.profileGeneration
          ? Math.max(maximum, Number(row.historyId)) : maximum, 0);
      watermarks.set(watermarkKey(input), String(reviewed));
      const result: LibraryProfileReviewState = { ...input, reviewedHistoryId: String(reviewed), updatedAt: Date.now() };
      return result;
    }
    if (method !== 'automation.library.submit' && method !== 'automation.library.enqueue') throw new Error(`Unexpected library fixture method ${method}`);
    const submitted = params?.mutation;
    if (!isLibraryMutation(submitted)) throw new Error('Library fixture expected a library mutation');
    const before = await readSnapshot(); const mutation = copy(submitted);
    const commandId = typeof params?.fixtureCommandId === 'string' ? params.fixtureCommandId : `owner-library-${(++serial).toString(16).padStart(32, '0')}`;
    const intent: LibraryIntent = { commandId, operation: mutation.operation,
      target: libraryTarget(mutation), expectedRevision: String(params?.expectedRevision), definitionDigest: String(params?.definitionDigest),
      commandHash: libraryCommandHash(mutation, { revision: String(params?.expectedRevision), definitionDigest: String(params?.definitionDigest) }), hostInstanceId: String(params?.hostInstanceId), createdAt: 1 };
    state.pending = intent;
    const command = (phase: LibraryCommandStatus['phase'], errorCode?: string, commandRevision?: string): LibraryCommandStatus => ({
      ...host(), commandId: intent.commandId, operation: intent.operation, target: intent.target, phase,
      ...(errorCode ? { errorCode } : {}), ...(commandRevision ? { revision: commandRevision } : {}),
    });
    if (method === 'automation.library.enqueue') {
      const admitted = { state: copy(state), acknowledgement: null };
      const loseAdmission = loseReply;
      loseReply = false;
      publishCommand(command('accepted'));
      const execution = { ...params, fixtureCommandId: intent.commandId };
      void Promise.resolve().then(async () => {
        publishCommand(command('started'));
        await handle('automation.library.submit', execution);
      }).catch(() => {});
      if (loseAdmission) throw new ControlCallError('timeout', 'Library admission reply lost after enqueue');
      return admitted;
    }
    const changed: ResourceVersion[] = [];
    const call = async (name: string, p: RpcParams, expected = '0') => business(name, p, { meta: { expectedRevision: expected }, onMetadata: (meta) => changed.push(...copy(meta?.resourceVersions ?? [])) });
    try {
      if (before.revision !== params?.expectedRevision || before.definitionDigest !== params?.definitionDigest) throw new ControlCallError('revision_conflict', 'Library changed');
      if (!catalog) throw new ControlCallError('protocol', 'The native library catalog is not loaded.');
      const current = catalog;
      const writeRecord = async (kind: AutomationKind, record: AutomationRecord, existing: string | undefined): Promise<void> => {
        let retained = '0';
        if (!existing) {
          try {
            await business('automation.get', { kind, id: record.id }, {
              onMetadata: (meta) => {
                retained = meta?.resourceVersions?.find((version) => version.scope === kind && version.id === record.id)?.revision ?? retained;
              },
            });
          } catch (failure) {
            const data = failure instanceof ControlCallError && object(failure.data) ? failure.data : undefined;
            const versions = data && Array.isArray(data.resourceVersions) ? data.resourceVersions : [];
            const version = versions.find((entry) => object(entry) && entry.scope === kind && entry.id === record.id && typeof entry.revision === 'string');
            if (version && object(version) && typeof version.revision === 'string') retained = version.revision;
          }
        }
        await call(existing ? 'automation.update' : 'automation.create',
          existing ? { kind, id: record.id, record } : { kind, record },
          existing ?? retained);
      };
      if (mutation.operation === 'create-profile') {
        activateGeneration(mutation.id);
        current.packs.push({ id: mutation.id, name: mutation.name, description: mutation.description, eventIds: [], actionIds: [] });
      }
      if (mutation.operation === 'rename-profile') {
        if (mutation.id === 'default') throw new ControlCallError('invalid_params', 'the default profile cannot be renamed');
        const pack = current.packs.find((entry) => entry.id === mutation.id);
        if (!pack) throw new ControlCallError('not_found', 'automation profile does not exist');
        pack.name = mutation.name;
      }
      if (mutation.operation === 'switch-profile') {
        const pack = current.packs.find((entry) => entry.id === mutation.id);
        const owned = { event: new Set(current.packs.flatMap((entry) => entry.eventIds)), action: new Set(current.packs.flatMap((entry) => entry.actionIds)) };
        const updates = [...before.definitions.events.map((record) => ({ kind: 'event', id: record.id, enabled: mutation.id === 'default' ? !owned.event.has(record.id) : !!pack?.eventIds.includes(record.id) })),
          ...before.definitions.actions.map((record) => ({ kind: 'action', id: record.id, enabled: mutation.id === 'default' ? !owned.action.has(record.id) : !!pack?.actionIds.includes(record.id) }))];
        await call('automation.set_enablement', { updates }); current.activeId = mutation.id;
      }
      if (mutation.operation === 'apply-template' || mutation.operation === 'import-profile') {
        const entries = mutation.operation === 'apply-template' ? [mutation.entry] : mutation.entries;
        for (const entry of entries) {
          for (const record of entry.actions) await call('automation.create', { kind: 'action', record });
          await call('automation.create', { kind: 'event', record: entry.event });
        }
        if (mutation.operation === 'import-profile') {
          activateGeneration(mutation.profile.id);
          current.packs = [...current.packs.filter((pack) => pack.id !== mutation.profile.id), { ...mutation.profile, eventIds: entries.map((entry) => entry.event.id), actionIds: entries.flatMap((entry) => entry.actions.map((record) => record.id)) }]; current.activeId = mutation.profile.id;
        } else {
          const pack = current.packs.find((pack) => pack.id === mutation.profileId);
          if (pack) { pack.eventIds.push(...entries.map((entry) => entry.event.id)); pack.actionIds.push(...entries.flatMap((entry) => entry.actions.map((record) => record.id))); }
        }
      }
      if (mutation.operation === 'delete-profile') {
        const pack = current.packs.find((pack) => pack.id === mutation.id);
        for (const [kind, ids] of [['event', pack?.eventIds ?? []], ['action', pack?.actionIds ?? []]] as const) for (const id of ids) {
          const version = before.resourceVersions.find((v) => v.scope === kind && v.id === id)?.revision ?? '0'; await call('automation.delete', { kind, id }, version);
        }
        current.packs = current.packs.filter((pack) => pack.id !== mutation.id); if (current.activeId === mutation.id) current.activeId = 'default';
        deleteGeneration(mutation.id);
      }
      if (mutation.operation === 'save-record') {
        const existing = before.resourceVersions.find((version) => version.scope === mutation.kind && version.id === mutation.record.id)?.revision;
        await writeRecord(mutation.kind, mutation.record, existing);
        transferMembership(current, mutation.kind, mutation.record.id, mutation.profileId);
      }
      if (mutation.operation === 'delete-record') {
        const version = before.resourceVersions.find((entry) => entry.scope === mutation.kind && entry.id === mutation.id)?.revision;
        if (!version) throw new ControlCallError('not_found', 'Owned record not found');
        await call('automation.delete', { kind: mutation.kind, id: mutation.id }, version);
        const key = mutation.kind === 'event' ? 'eventIds' : 'actionIds';
        current.packs = current.packs.map((pack) => ({ ...pack, [key]: pack[key].filter((id) => id !== mutation.id) }));
      }
      if (mutation.operation === 'assign-record') transferMembership(current, mutation.kind, mutation.id, mutation.profileId);
      if (mutation.operation === 'reset-profile') {
        const input: LibraryProfileReview = {
          hostId: before.hostId,
          profileId: mutation.profileId,
          profileGeneration: mutation.profileGeneration,
        };
        checkScope(input);
        const targets = resetTargets(input, mutation.kind, mutation.recordId).sort((left, right) =>
          Number(left.kind !== 'action') - Number(right.kind !== 'action') ||
          right.lastHistoryId - left.lastHistoryId || left.id.localeCompare(right.id));
        const targetEvents = new Set(targets.filter((target) => target.kind === 'event').map((target) => target.id));
        for (const action of targets.filter((target) => target.kind === 'action' && target.beforeRecord === null)) {
          const outsideReference = before.definitions.events.some((event) =>
            !targetEvents.has(event.id) && event.actionIds.includes(action.id));
          if (outsideReference) {
            throw new ControlCallError('invalid_params', 'automation profile reset action is still referenced outside its scope');
          }
        }
        for (const target of targets) {
          const liveRevision = before.resourceVersions.find((version) => version.scope === target.kind && version.id === target.id)?.revision;
          const liveOwner = liveRevision ? ownerMap(current).get(`${target.kind}:${target.id}`) ?? 'default' : null;
          if (liveOwner !== target.lastAfterOwner) throw new ControlCallError('invalid_params', 'automation profile reset scope drifted from its projection');
          if (target.beforeRecord === null) {
            if (liveRevision) await call('automation.delete', { kind: target.kind, id: target.id }, liveRevision);
            transferMembership(current, target.kind, target.id, 'default');
          } else {
            if (target.beforeOwner === null) throw new ControlCallError('invalid_params', 'automation profile reset baseline owner is unavailable');
            await writeRecord(target.kind, target.beforeRecord, liveRevision);
            transferMembership(current, target.kind, target.id, target.beforeOwner);
          }
        }
      }
      if (mutation.operation === 'import-templates') for (const template of mutation.templates) current.templates = [...current.templates.filter((entry) => entry.id !== template.id), copy(template)];
      if (mutation.operation === 'delete-template') current.templates = current.templates.filter((entry) => entry.id !== mutation.id);
    } catch (failure) {
      const code = failure instanceof ControlCallError ? failure.code : 'invalid_params';
      state.recent.unshift({ intent, outcome: 'rejected', receipt: null, errorCode: code, recordedAt: 2 }); state.pending = null;
      publishCommand(command('rejected', code));
      return { state: copy(state), acknowledgement: null };
    }
    revision = String(BigInt(revision) + 1n);
    const after = await readSnapshot();
    projectHistory(before, before.catalog, after, after.catalog, intent);
    const catalogVersion: ResourceVersion = { kind: 'automation', scope: 'library', id: 'catalog', revision };
    const versions = [catalogVersion,
      ...[...new Map(changed.map((version) => [`${version.scope}:${version.id}`, version])).values()].sort((a, b) => scalarCompare(a.scope, b.scope) || scalarCompare(a.id, b.id))];
    const receipt = { revision, catalogDigest: fixtureDigest(catalog), definitionDigest: after.definitionDigest, versionsDigest: fixtureDigest(versions), affectedResources: versions.length };
    state.recent.unshift({ intent, outcome: 'succeeded', receipt, errorCode: null, recordedAt: 2 }); state.recent = state.recent.slice(0, 16); state.pending = null;
    publishCommand(command('succeeded', undefined, revision));
    if (loseReply) { loseReply = false; throw new ControlCallError('timeout', 'Library reply lost after commit'); }
    return { state: copy(state), acknowledgement: { value: receipt, resourceVersions: versions, hostInstanceId: host().hostInstanceId,
      command: { commandId: intent.commandId, state: 'succeeded', resource: { kind: 'automation', scope: 'library', id: 'catalog' }, committedAt: 2 } } };
  }
  return { handle, readSnapshot, state: () => state, setState: (next: LibraryState) => { state = copy(next); }, setCatalog: (next: LibraryCatalog) => { catalog = copy(next); }, loseNextReply: () => { loseReply = true; },
    onCommandEvent: (listener: (command: LibraryCommandStatus) => void) => { publishCommand = listener; } };
}
