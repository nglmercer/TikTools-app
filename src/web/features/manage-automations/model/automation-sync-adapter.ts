import { shallowRef } from 'vue';
import {
  noSyncCapabilities,
  type JsonValue,
  type SyncAdapter,
  type SyncCapabilities,
  type SyncChange,
  type SyncOperation,
} from '@/entities/cloud-sync/api/sync-adapter.ts';
import { advanceSnapshot, readSnapshot, snapshotRevision, writeSnapshot, type SectionSnapshot } from '@/entities/cloud-sync/lib/snapshot-store.ts';
import { jsonEqual } from '@/shared/ui/json/json-diff.ts';
import { ControlCallError } from '@/shared/api/control-client.ts';
import type { LiveAction, LiveEvent } from '../../../../automation/behavior/types.ts';
import type { AutomationHost, AutomationRecordVersion, AutomationRevision, AutomationWriteBase } from '@/entities/automation/model/record-versions.ts';
import type { ProfilePack } from '@/entities/rule-template/lib/rule-profiles.ts';
import type {
  LibraryHistoryPage,
  LibraryHistoryQuery,
  LibraryMutation,
  LibraryProfileReview,
  LibraryProfileReviewState,
  LibrarySnapshot,
} from '@/entities/rule-template/model/library-contracts.ts';
import {
  decodeScopedChangeId,
  encodeScopedChangeId,
  netProfileHistoryChanges,
  readRecentProfileHistory,
  readUnreviewedProfileHistory,
  type AutomationProfileScope,
} from './automation-profile-history.ts';

type AutoRecord = LiveEvent | LiveAction;
export type AutomationSyncKind = 'event' | 'action';
type ResetProfileMutation = Extract<LibraryMutation, { operation: 'reset-profile' }>;

export interface AutomationScopedHistoryDeps {
  snapshot: () => LibrarySnapshot | null;
  /** True for a persistent Owner-library host; false for the memory compatibility host. */
  usesLibrary: () => boolean;
  supported?: () => boolean | undefined;
  refreshSnapshot?: () => Promise<LibrarySnapshot>;
  history: (input: LibraryHistoryQuery) => Promise<LibraryHistoryPage>;
  review: (input: LibraryProfileReview) => Promise<LibraryProfileReviewState>;
  reset: (mutation: ResetProfileMutation) => Promise<void>;
}

export interface AutomationSyncDeps {
  kind: AutomationSyncKind;
  /** The records of this kind in the active library. */
  records: () => readonly AutoRecord[];
  /** False until the host has delivered its definitions; an empty list then is not a deletion. */
  loaded: () => boolean;
  read: (kind: AutomationSyncKind, id: string) => Promise<AutomationRecordVersion>;
  save: (record: AutoRecord, base: AutomationWriteBase) => Promise<unknown>;
  remove: (kind: AutomationSyncKind, id: string, revision: AutomationRevision, host?: AutomationHost | null) => Promise<void>;
  t: (key: string, params?: Record<string, unknown>) => string;
  /** Compatibility ownership catalog used only when exact host history is unavailable. */
  profilePacks?: () => readonly ProfilePack[];
  host?: () => AutomationHost | null;
  /** Exact host-owned scoped history. Absence means the browser fallback is read-only. */
  scoped?: AutomationScopedHistoryDeps;
  /** Owning profile selected in the automation UI. Undefined means every exact scope is visible. */
  ownerProfileId?: () => string | undefined;
  /**
   * Where the reference copy lives; defaults to this browser's storage. `advance` replaces it on
   * purpose (mark as reviewed) and tells readers to compare again; `write` only seeds it.
   */
  snapshots?: {
    read: (scope: string) => SectionSnapshot | null;
    write: (scope: string, snapshot: SectionSnapshot) => void;
    advance?: (scope: string, snapshot: SectionSnapshot) => void;
  };
}

interface AdapterScope extends AutomationProfileScope {
  exact: boolean;
  libraryRevision: string;
}

const toJson = (value: unknown): JsonValue => JSON.parse(JSON.stringify(value)) as JsonValue;
const numberId = (value: string): number => /^[0-9]+$/.test(value) ? Number(value) : 0;

function payloadName(value: unknown, fallback: string): string {
  if (value !== null && typeof value === 'object' && !Array.isArray(value)) {
    const name = (value as { name?: unknown }).name;
    if (typeof name === 'string' && name.trim()) return name;
  }
  return fallback;
}

function scopeKey(kind: AutomationSyncKind, scope: AdapterScope): string {
  const generation = scope.profileGeneration > 0 ? String(scope.profileGeneration) : 'compatibility';
  return [
    `automation-${kind}`,
    encodeURIComponent(scope.hostId),
    encodeURIComponent(scope.profileId),
    generation,
  ].join('.');
}

function scopesFromSnapshot(snapshot: LibrarySnapshot, defaultName: string, exact: boolean): AdapterScope[] {
  const names = new Map(snapshot.catalog.packs.map((pack) => [pack.id, pack.name]));
  return Object.entries(snapshot.profileGenerations)
    .map(([profileId, profileGeneration]) => ({
      hostId: snapshot.hostId,
      profileId,
      profileGeneration,
      profileName: profileId === 'default' ? defaultName : names.get(profileId) ?? profileId,
      exact,
      libraryRevision: snapshot.revision,
    }))
    .sort((left, right) => (left.profileId === 'default' ? -1 : right.profileId === 'default' ? 1 : left.profileId.localeCompare(right.profileId)));
}

function ownerOf(packs: readonly ProfilePack[], kind: AutomationSyncKind, recordId: string): string {
  const membership = kind === 'action' ? 'actionIds' : 'eventIds';
  return packs.find((pack) => pack[membership].includes(recordId))?.id ?? 'default';
}

function envelope(record: JsonValue, scope: AdapterScope, libraryRevision: string): JsonValue {
  return {
    record,
    ownerProfileId: scope.profileId,
    profileGeneration: scope.profileGeneration,
    libraryRevision,
    capturedAt: Date.now(),
  } as JsonValue;
}

function envelopeRecord(value: JsonValue | undefined): JsonValue | undefined {
  if (value === null || value === undefined || typeof value !== 'object' || Array.isArray(value)) return undefined;
  return (value as { record?: JsonValue }).record;
}

/**
 * Events or actions of the automation library.
 *
 * Exact host-owned history is primary. The browser snapshot store remains only a scoped
 * compatibility fallback for memory/old hosts; destructive reset/review is exposed solely
 * when an exact host/profile/generation scope is available.
 */
export function createAutomationSyncAdapter(deps: AutomationSyncDeps): SyncAdapter {
  const scopeId = deps.kind === 'event' ? 'events' : 'actions';
  const snapshots = deps.snapshots ?? { read: readSnapshot, write: writeSnapshot, advance: advanceSnapshot };
  const historyUnsupported = shallowRef(false);
  const historyProbed = shallowRef<string | null>(null);
  const defaultProfileName = () => deps.t('automations.profile.default');
  let listedScopes = new Map<string, AdapterScope>();
  let listedChangeScopes = new Map<string, AdapterScope>();

  const exactSnapshot = (): LibrarySnapshot | null => deps.scoped?.snapshot() ?? null;
  const hostKey = (snapshot: LibrarySnapshot): string => `${snapshot.hostId}\0${snapshot.hostInstanceId}`;
  const exactAvailable = (): boolean => {
    const scoped = deps.scoped;
    const snapshot = scoped?.snapshot() ?? null;
    return !!scoped && !!snapshot && !historyUnsupported.value && scoped.supported?.() !== false && historyProbed.value === hostKey(snapshot);
  };
  const exactScopes = (snapshot: LibrarySnapshot): AdapterScope[] => scopesFromSnapshot(snapshot, defaultProfileName(), true);
  const selectedExactScopes = (snapshot: LibrarySnapshot): AdapterScope[] => {
    const scopes = exactScopes(snapshot);
    const selected = deps.ownerProfileId?.();
    if (!selected) return scopes;
    return scopes.filter((scope) => scope.profileId === selected);
  };
  const profileName = (snapshot: LibrarySnapshot, profileId: string): string =>
    profileId === 'default' ? defaultProfileName() : snapshot.catalog.packs.find((pack) => pack.id === profileId)?.name ?? profileId;

  function compatibilityScopes(snapshot: LibrarySnapshot | null): AdapterScope[] {
    if (snapshot) return scopesFromSnapshot(snapshot, defaultProfileName(), false);
    const hostId = deps.host?.()?.hostId ?? 'memory-host';
    const packs = deps.profilePacks?.() ?? [];
    return [
      { hostId, profileId: 'default', profileGeneration: 0, profileName: defaultProfileName(), exact: false, libraryRevision: '0' },
      ...packs.map((pack) => ({ hostId, profileId: pack.id, profileGeneration: 0, profileName: pack.name, exact: false, libraryRevision: '0' })),
    ];
  }

  function rememberChange(change: { scope: AdapterScope; recordId: string }): string {
    const id = encodeScopedChangeId(change.scope.profileId, change.recordId);
    listedScopes.set(id, change.scope);
    listedChangeScopes.set(change.scope.profileId, change.scope);
    return id;
  }

  async function exactList(snapshot: LibrarySnapshot): Promise<SyncChange[]> {
    const scoped = deps.scoped;
    if (!scoped) return [];
    listedScopes = new Map();
    listedChangeScopes = new Map();
    const out: SyncChange[] = [];
    for (const scope of selectedExactScopes(snapshot)) {
      const rows = await readUnreviewedProfileHistory(scoped.history, scope, deps.kind);
      for (const change of netProfileHistoryChanges(rows, scope, deps.kind)) {
        const transferred = change.beforeOwnerProfileId !== change.afterOwnerProfileId;
        const before = change.before === undefined ? undefined : toJson(change.before);
        const after = change.after === undefined ? undefined : toJson(change.after);
        out.push({
          id: rememberChange({ scope, recordId: change.recordId }),
          kind: deps.kind,
          name: payloadName(after === undefined ? before : after, change.recordId),
          status: change.status,
          side: 'local',
          ...(before === undefined ? {} : { before }),
          ...(after === undefined ? {} : { after }),
          device: scope.profileName,
          valuesHidden: change.valuesHidden,
          ...(transferred ? {
            notice: deps.t('syncChanges.automationTransfer', {
              from: change.beforeOwnerProfileId ? profileName(snapshot, change.beforeOwnerProfileId) : scope.profileName,
              to: change.afterOwnerProfileId ? profileName(snapshot, change.afterOwnerProfileId) : scope.profileName,
            }),
          } : {}),
        });
      }
    }
    return out;
  }

  function writeCompatibilitySnapshot(scope: AdapterScope, current: Map<string, JsonValue>, revision: string): void {
    snapshots.write(scopeKey(deps.kind, scope), Object.fromEntries(
      [...current].map(([id, record]) => [id, envelope(record, scope, revision)]),
    ) as SectionSnapshot);
  }

  function compatibilityList(snapshot: LibrarySnapshot | null): SyncChange[] {
    listedScopes = new Map();
    listedChangeScopes = new Map();
    const packs = snapshot?.catalog.packs ?? deps.profilePacks?.() ?? [];
    const revision = snapshot?.revision ?? '0';
    const out: SyncChange[] = [];
    const requested = deps.ownerProfileId?.();
    for (const scope of compatibilityScopes(snapshot)) {
      if (requested && scope.profileId !== requested) continue;
      const current = new Map(deps.records()
        .filter((record) => ownerOf(packs, deps.kind, record.id) === scope.profileId)
        .map((record) => [record.id, toJson(record)]));
      const key = scopeKey(deps.kind, scope);
      const base = snapshots.read(key);
      if (base === null) {
        writeCompatibilitySnapshot(scope, current, revision);
        continue;
      }
      for (const [id, value] of current) {
        const before = envelopeRecord(base[id]);
        const idOut = encodeScopedChangeId(scope.profileId, id);
        if (before === undefined) {
          out.push({ id: idOut, kind: deps.kind, name: payloadName(value, id), status: 'added', side: 'local', after: value, device: scope.profileName });
        } else if (!jsonEqual(before, value)) {
          out.push({ id: idOut, kind: deps.kind, name: payloadName(value, id), status: 'modified', side: 'local', before, after: value, device: scope.profileName });
        }
      }
      for (const [id, stored] of Object.entries(base)) {
        if (current.has(id)) continue;
        const before = envelopeRecord(stored);
        if (before === undefined) continue;
        out.push({
          id: encodeScopedChangeId(scope.profileId, id),
          kind: deps.kind,
          name: payloadName(before, id),
          status: 'deleted',
          side: 'local',
          before,
          device: scope.profileName,
        });
      }
    }
    return out;
  }

  const missingHistory = (failure: unknown): boolean =>
    failure instanceof ControlCallError && ['method_not_found', 'capability_unavailable'].includes(failure.code);

  async function exactListWithRefresh(snapshot: LibrarySnapshot): Promise<SyncChange[]> {
    try {
      const changes = await exactList(snapshot);
      historyProbed.value = hostKey(snapshot);
      return changes;
    } catch (failure) {
      const retryable = failure instanceof ControlCallError && ['stale_profile_generation', 'host_restarted'].includes(failure.code);
      if (!retryable || !deps.scoped?.refreshSnapshot) throw failure;
      const refreshed = await deps.scoped.refreshSnapshot();
      const changes = await exactList(refreshed);
      historyProbed.value = hostKey(refreshed);
      return changes;
    }
  }

  async function list(): Promise<SyncChange[]> {
    if (!deps.loaded()) return [];
    const scoped = deps.scoped;
    const snapshot = scoped?.snapshot() ?? null;
    if (scoped?.usesLibrary() && !snapshot) {
      listedScopes = new Map();
      listedChangeScopes = new Map();
      return [];
    }
    if (scoped && snapshot && !historyUnsupported.value && scoped.supported?.() !== false) {
      try {
        return await exactListWithRefresh(snapshot);
      } catch (failure) {
        if (!missingHistory(failure)) throw failure;
        historyUnsupported.value = true;
        historyProbed.value = null;
      }
    }
    return compatibilityList(snapshot);
  }

  function requireScoped(): AutomationScopedHistoryDeps {
    const scoped = deps.scoped;
    if (!scoped || !exactAvailable()) {
      throw new ControlCallError('capability_unavailable', 'Exact automation profile history is unavailable on this host.');
    }
    return scoped;
  }

  function listedScope(id: string): AdapterScope {
    const decoded = decodeScopedChangeId(id);
    const scope = decoded ? listedScopes.get(id) : undefined;
    if (!decoded || !scope || scope.profileId !== decoded.profileId) {
      throw new ControlCallError('stale_profile_generation', 'Read the current profile history before resetting it.');
    }
    return scope;
  }

  function requireUnchangedListedScope(scoped: AutomationScopedHistoryDeps, scope: AdapterScope): void {
    if (scoped.snapshot()?.revision !== scope.libraryRevision) {
      throw new ControlCallError('revision_conflict', 'Read the current profile history before resetting or reviewing it.');
    }
  }

  async function reset(id: string): Promise<void> {
    const scoped = requireScoped();
    const decoded = decodeScopedChangeId(id);
    const scope = listedScope(id);
    if (!decoded) return;
    requireUnchangedListedScope(scoped, scope);
    await scoped.reset({
      operation: 'reset-profile',
      profileId: scope.profileId,
      profileGeneration: scope.profileGeneration,
      kind: deps.kind,
      recordId: decoded.recordId,
    });
  }

  async function resetAll(): Promise<void> {
    const scoped = requireScoped();
    const scopes = [...listedChangeScopes.values()];
    for (const scope of scopes) requireUnchangedListedScope(scoped, scope);
    for (const scope of scopes) {
      await scoped.reset({
        operation: 'reset-profile',
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        kind: deps.kind,
      });
    }
  }

  async function markReviewed(): Promise<void> {
    const scoped = requireScoped();
    for (const scope of listedChangeScopes.values()) requireUnchangedListedScope(scoped, scope);
    for (const scope of listedChangeScopes.values()) {
      await scoped.review({
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
      });
    }
  }

  const capabilities: SyncCapabilities = {
    ...noSyncCapabilities,
    get reset() { return exactAvailable(); },
    get history() { return exactAvailable(); },
    get markReviewed() { return exactAvailable(); },
  };

  function historyOperationKind(operation: string): SyncOperation['kind'] {
    return operation === 'reset-profile' ? 'reset' : 'sync';
  }

  async function history(): Promise<SyncOperation[]> {
    const scoped = requireScoped();
    const snapshot = exactSnapshot();
    if (!snapshot) throw new ControlCallError('capability_unavailable', 'Read the current library before reading profile history.');
    const scopes = selectedExactScopes(snapshot);
    const rows = [];
    for (const scope of scopes) rows.push(...await readRecentProfileHistory(scoped.history, scope, deps.kind));
    const grouped = new Map<string, typeof rows>();
    for (const row of rows) {
      const group = grouped.get(row.commandId) ?? [];
      group.push(row);
      grouped.set(row.commandId, group);
    }
    const operations: SyncOperation[] = [];
    for (const [commandId, entries] of grouped) {
      entries.sort((left, right) => numberId(left.historyId) - numberId(right.historyId));
      const first = entries[0];
      if (!first) continue;
      const merged = new Map<string, SyncChange>();
      for (const row of entries) {
        const transfer = row.operation === 'record-transfer';
        const key = transfer ? `${row.recordKind}:${row.recordId}:transfer` : row.historyId;
        if (merged.has(key)) continue;
        const before = row.beforePayloadState === 'full' && row.before !== undefined ? toJson(row.before) : undefined;
        const after = row.afterPayloadState === 'full' && row.after !== undefined ? toJson(row.after) : undefined;
        const status = before === undefined ? 'added' : after === undefined ? 'deleted' : 'modified';
        const scopeName = profileName(snapshot, row.profileId);
        const device = transfer
          ? deps.t('syncChanges.automationTransferShort', {
            from: row.beforeOwnerProfileId ? profileName(snapshot, row.beforeOwnerProfileId) : scopeName,
            to: row.afterOwnerProfileId ? profileName(snapshot, row.afterOwnerProfileId) : scopeName,
          })
          : scopeName;
        merged.set(key, {
          id: `${commandId}:${row.historyId}`,
          kind: row.recordKind,
          name: payloadName(after === undefined ? before : after, row.recordId),
          status,
          side: 'local',
          ...(before === undefined ? {} : { before }),
          ...(after === undefined ? {} : { after }),
          device,
          valuesHidden: row.beforePayloadState !== 'full' && row.beforePayloadState !== 'none' ||
            row.afterPayloadState !== 'full' && row.afterPayloadState !== 'none',
        });
      }
      operations.push({
        id: commandId,
        kind: historyOperationKind(first.parentOperation),
        title: deps.t(`libraryRecovery.${first.parentOperation}`),
        at: Math.max(...entries.map((entry) => entry.createdAt)),
        changes: [...merged.values()],
      });
    }
    return operations.sort((left, right) => right.at - left.at);
  }

  return {
    scope: { id: scopeId, label: deps.t(`syncChanges.scopes.${scopeId}`) },
    capabilities,
    requiresCloud: false,
    kindLabel: (kind) => deps.t(`syncChanges.kinds.${kind}`),
    watchSource: () => [deps.records(), snapshotRevision(), deps.scoped?.snapshot(), deps.scoped?.supported?.(), deps.ownerProfileId?.(), historyUnsupported.value, historyProbed.value],
    notice: () => deps.t(exactAvailable() ? 'syncChanges.automationsScopedNotice' : 'syncChanges.automationsNotice'),
    list,
    reset,
    resetAll,
    markReviewed,
    history,
  };
}
