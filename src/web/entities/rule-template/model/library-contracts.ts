import type { BehaviorSnapshot } from '../../../../automation/behavior/types.ts';
import { ControlCallError, type CommandReceipt, type ResourceVersion } from '@/shared/api/control-client.ts';
import { exact, object } from '@/entities/automation/model/definition-contracts.ts';
import { assertRecord, validRevision, type AutomationKind, type AutomationRecord } from '@/entities/automation/model/record-versions.ts';
import { sourceNumbersSafe } from '@/shared/lib/json-source.ts';
import { parseRuleTemplate, type AppliedRuleTemplate, type RuleTemplate } from '../lib/rule-templates.ts';
import type { ProfilePack } from '../lib/rule-profiles.ts';
import { canonicalJson, scalarCompare } from '@/shared/lib/canonical-json.ts';
import { sha256 } from '@/shared/lib/sha256.ts';

export type LibraryMutation =
  | { operation: 'create-profile'; id: string; name: string; description: string }
  | { operation: 'switch-profile' | 'delete-profile'; id: string }
  | { operation: 'rename-profile'; id: string; name: string }
  | { operation: 'apply-template'; entry: AppliedRuleTemplate; profileId: string; additionalEntries?: AppliedRuleTemplate[]; templates?: RuleTemplate[] }
  | { operation: 'import-profile'; profile: { id: string; name: string; description: string }; entries: AppliedRuleTemplate[]; templates?: RuleTemplate[] }
  | { operation: 'save-record'; kind: AutomationKind; record: AutomationRecord; profileId: string }
  | { operation: 'delete-record'; kind: AutomationKind; id: string }
  | { operation: 'assign-record'; kind: AutomationKind; id: string; profileId: string }
  | { operation: 'reset-profile'; profileId: string; profileGeneration: number; kind?: AutomationKind; recordId?: string }
  | { operation: 'import-templates'; templates: RuleTemplate[] }
  | { operation: 'delete-template'; id: string };
export type LibraryOperation = LibraryMutation['operation'];
export interface LibraryCatalog { packs: ProfilePack[]; activeId: string; templates: RuleTemplate[] }
export interface LibrarySnapshot {
  hostId: string; hostInstanceId: string; revision: string; definitionDigest: string;
  profileGenerations: Record<string, number>; catalog: LibraryCatalog; definitions: BehaviorSnapshot; resourceVersions: ResourceVersion[];
}
export interface LibraryCloudProvenance { origin: string; accountId: string; documentId: string; revision: string; sha256: string }
export interface LibraryIntent {
  commandId: string; operation: LibraryOperation; target: string; expectedRevision: string;
  definitionDigest: string; commandHash: string; hostInstanceId: string; createdAt: number; provenance?: LibraryCloudProvenance | null;
}
export interface LibraryReceipt { revision: string; catalogDigest: string; definitionDigest: string; versionsDigest: string; affectedResources: number }
export interface LibraryRecord { intent: LibraryIntent; outcome: 'succeeded' | 'rejected' | 'reviewed-unknown'; receipt: LibraryReceipt | null; errorCode: string | null; recordedAt: number }
export interface LibraryState { hostId: string; hostInstanceId: string; pending: LibraryIntent | null; recent: LibraryRecord[] }
export interface LibraryAcknowledgement { value: LibraryReceipt; resourceVersions: ResourceVersion[]; command: CommandReceipt; hostInstanceId: string }
export interface LibrarySubmission { state: LibraryState; acknowledgement: LibraryAcknowledgement | null }
export type LibraryCommandPhase = 'accepted' | 'started' | 'succeeded' | 'rejected' | 'unconfirmed';
export interface LibraryCommandStatus {
  hostId: string; hostInstanceId: string; commandId: string; operation: LibraryOperation; target: string;
  phase: LibraryCommandPhase; errorCode?: string; revision?: string;
}
export type LibraryHistoryPayloadState = 'none' | 'full' | 'digest' | 'redacted';
export type LibraryRecordOperation = 'record-create' | 'record-update' | 'record-delete' | 'record-transfer';
export interface LibraryHistoryQuery { hostId: string; profileId: string; profileGeneration: number; before?: string; limit: number }
export interface LibraryHistoryEntry {
  historyId: string; hostId: string; commandId: string; libraryRevision: string; groupId: string;
  parentOperation: LibraryOperation; operation: LibraryRecordOperation; profileId: string; profileGeneration: number;
  recordKind: AutomationKind; recordId: string; recordRevision: string;
  beforeOwnerProfileId: string | null; afterOwnerProfileId: string | null;
  beforePayloadState: LibraryHistoryPayloadState; before?: AutomationRecord; beforeDigest?: string;
  afterPayloadState: LibraryHistoryPayloadState; after?: AutomationRecord; afterDigest?: string;
  actorPrincipalId?: string; actorSessionId?: string; createdAt: number;
}
export interface LibraryHistoryPage {
  hostId: string; profileId: string; profileGeneration: number; reviewedHistoryId: string;
  items: LibraryHistoryEntry[]; nextBefore?: string; truncated: boolean;
}
export interface LibraryProfileReview { hostId: string; profileId: string; profileGeneration: number }
export interface LibraryProfileReviewState extends LibraryProfileReview { reviewedHistoryId: string; updatedAt: number }
export const libraryOperations: readonly LibraryOperation[] = ['create-profile', 'switch-profile', 'delete-profile', 'rename-profile', 'apply-template', 'import-profile', 'save-record', 'delete-record', 'assign-record', 'reset-profile', 'import-templates', 'delete-template'];
export const stableLibraryJson = canonicalJson;
export const libraryDigest = (value: unknown): string => sha256(canonicalJson(value));
export const libraryCommandHash = (mutation: LibraryMutation, context: Pick<LibrarySnapshot, 'revision' | 'definitionDigest'>, provenance?: LibraryCloudProvenance | null): string => {
  const params: Record<string, unknown> = { mutation, definitionDigest: context.definitionDigest };
  if (provenance) params.cloudProvenance = provenance;
  return libraryDigest({ method: 'automation.library.apply', params, expectedRevision: context.revision });
};
export function libraryDefinitionDigest(definitions: { actions: readonly { id: string }[]; events: readonly { id: string }[] }, resourceVersions: ResourceVersion[]): string {
  return libraryDigest({ actions: [...definitions.actions].sort((a, b) => scalarCompare(a.id, b.id)), events: [...definitions.events].sort((a, b) => scalarCompare(a.id, b.id)),
    resourceVersions: [...resourceVersions].sort((a, b) => scalarCompare(a.scope, b.scope) || scalarCompare(a.id, b.id)) });
}
export const sameLibraryHost = (a: { hostId: string; hostInstanceId: string }, b: { hostId: string; hostInstanceId: string }): boolean => a.hostId === b.hostId && a.hostInstanceId === b.hostInstanceId;
const digest = (v: unknown): v is string => typeof v === 'string' && /^[a-f0-9]{64}$/.test(v);
const rustTrim = (value: string) => value.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, '');
const text = (v: unknown, max = 256): v is string => typeof v === 'string' && v.length > 0 && new TextEncoder().encode(v).length <= max && rustTrim(v) === v && !/\p{Cc}/u.test(v);
const id = (v: unknown): v is string => text(v, 128) && !v.includes('*');
const profileId = (v: unknown): v is string => typeof v === 'string' && !!v && Array.from(v).length <= 64 && rustTrim(v) === v && !/\p{Cc}/u.test(v);
const targetId = (v: unknown, operation: LibraryOperation): v is string =>
  typeof v === 'string' && (operation === 'import-templates' ? v === 'templates' :
    operation === 'assign-record' || operation === 'save-record' || operation === 'delete-record' ? id(v) : profileId(v));
const time = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
const invalid = (): never => { throw new ControlCallError('protocol', 'Invalid native Owner library response.'); };
const templateValue = (value: unknown): boolean => object(value) && value.templateVersion === 1 && profileId(value.id) &&
  (typeof value.title === 'string' || object(value.title) && typeof value.title.default === 'string') &&
  Array.isArray(value.actions) && value.actions.length > 0 && value.actions.length <= 8 && value.actions.every((action) => object(action) && typeof action.name === 'string' && typeof action.typeId === 'string') &&
  object(value.event) && typeof value.event.name === 'string' && typeof value.event.trigger === 'string' && parseRuleTemplate(value).ok;
const errors = ['revision_conflict', 'not_found', 'invalid_params', 'forbidden', 'capability_unavailable', 'host_restarted', 'too_large'];
export function libraryTarget(mutation: LibraryMutation): string {
  if ('id' in mutation) return mutation.id;
  if (mutation.operation === 'save-record') return mutation.record.id;
  if (mutation.operation === 'apply-template' || mutation.operation === 'reset-profile') return mutation.profileId;
  if (mutation.operation === 'import-profile') return mutation.profile.id;
  return 'templates';
}
function parseIntent(v: unknown): LibraryIntent {
  const baseKeys = ['commandId', 'operation', 'target', 'expectedRevision', 'definitionDigest', 'commandHash', 'hostInstanceId', 'createdAt'];
  if (!(exact(v, baseKeys) || exact(v, [...baseKeys, 'provenance'])) ||
    typeof v.commandId !== 'string' || !/^owner-library-[0-9a-f]{32}$/.test(v.commandId) || !operationName(v.operation) ||
    !targetId(v.target, v.operation) ||
    !validRevision(v.expectedRevision) || !digest(v.definitionDigest) || !digest(v.commandHash) || !text(v.hostInstanceId) || !time(v.createdAt)) return invalid();
  const intent: LibraryIntent = { commandId: v.commandId, operation: v.operation, target: v.target,
    expectedRevision: v.expectedRevision, definitionDigest: v.definitionDigest, commandHash: v.commandHash,
    hostInstanceId: v.hostInstanceId, createdAt: v.createdAt };
  if (v.provenance != null) {
    const p = v.provenance;
    if (!exact(p, ['origin', 'accountId', 'documentId', 'revision', 'sha256']) || !text(p.origin, 512) || !text(p.accountId, 128) ||
      typeof p.documentId !== 'string' || typeof p.revision !== 'string' || !digest(p.sha256)) return invalid();
    intent.provenance = { origin: p.origin, accountId: p.accountId, documentId: p.documentId, revision: p.revision, sha256: p.sha256 };
  } else if (Object.hasOwn(v, 'provenance')) intent.provenance = null;
  return intent;
}
function parseReceipt(v: unknown, intent: LibraryIntent): LibraryReceipt {
  if (!exact(v, ['revision', 'catalogDigest', 'definitionDigest', 'versionsDigest', 'affectedResources']) || !validRevision(v.revision) ||
    BigInt(v.revision) !== BigInt(intent.expectedRevision) + 1n || !digest(v.catalogDigest) || !digest(v.definitionDigest) || !digest(v.versionsDigest) ||
    typeof v.affectedResources !== 'number' || !Number.isSafeInteger(v.affectedResources) || v.affectedResources < 1 || v.affectedResources > 4_294_967_295) return invalid();
  return { revision: v.revision, catalogDigest: v.catalogDigest, definitionDigest: v.definitionDigest,
    versionsDigest: v.versionsDigest, affectedResources: v.affectedResources };
}
export function parseLibraryState(v: unknown): LibraryState {
  if (!exact(v, ['hostId', 'hostInstanceId', 'pending', 'recent']) || !text(v.hostId) || !text(v.hostInstanceId) || !Array.isArray(v.recent) || v.recent.length > 16) return invalid();
  const pending = v.pending === null ? null : parseIntent(v.pending);
  const recent: LibraryRecord[] = v.recent.map((entry) => {
    if (!exact(entry, ['intent', 'outcome', 'receipt', 'errorCode', 'recordedAt']) || !['succeeded', 'rejected', 'reviewed-unknown'].includes(entry.outcome as string) || !time(entry.recordedAt)) return invalid();
    const intent = parseIntent(entry.intent);
    if (entry.outcome === 'succeeded') {
      if (entry.errorCode !== null) return invalid();
      return { intent, outcome: 'succeeded', receipt: parseReceipt(entry.receipt, intent), errorCode: null, recordedAt: entry.recordedAt };
    }
    if (entry.receipt !== null || (entry.outcome === 'rejected' ? !errors.includes(entry.errorCode as string) : entry.errorCode !== null)) return invalid();
    return { intent, outcome: entry.outcome as 'rejected' | 'reviewed-unknown', receipt: null, errorCode: entry.errorCode as string | null, recordedAt: entry.recordedAt };
  });
  const ids = recent.map((record) => record.intent.commandId);
  if (new Set(ids).size !== ids.length || pending && ids.includes(pending.commandId)) return invalid();
  return { hostId: v.hostId, hostInstanceId: v.hostInstanceId, pending, recent };
}
function parseVersions(v: unknown, library: boolean): ResourceVersion[] {
  if (!Array.isArray(v)) return invalid();
  const seen = new Set<string>();
  const versions: ResourceVersion[] = [];
  let catalog = 0;
  let previous: ResourceVersion | null = null;
  for (const [index, version] of v.entries()) {
    if (!exact(version, ['kind', 'scope', 'id', 'revision']) || version.kind !== 'automation' || typeof version.scope !== 'string' || !id(version.id) || !validRevision(version.revision) ||
      (library && index === 0 ? version.scope !== 'library' || version.id !== 'catalog' : !['action', 'event'].includes(version.scope))) return invalid();
    const entry: ResourceVersion = { kind: 'automation', scope: version.scope, id: version.id, revision: version.revision };
    if (version.scope === 'library') ++catalog;
    else {
      if (previous && (scalarCompare(previous.scope, entry.scope) || scalarCompare(previous.id, entry.id)) >= 0) return invalid();
      previous = entry;
    }
    const key = `${entry.scope}:${entry.id}`;
    if (seen.has(key)) return invalid();
    seen.add(key);
    versions.push(entry);
  }
  if (library && catalog !== 1) return invalid();
  return versions;
}
const exactWithOptional = (v: unknown, required: readonly string[], optional: readonly string[] = []): v is Record<string, unknown> =>
  object(v) && required.every((key) => Object.hasOwn(v, key)) && Object.keys(v).every((key) => required.includes(key) || optional.includes(key));
const historyCursor = (v: unknown): v is string => typeof v === 'string' && /^[1-9][0-9]{0,15}$/.test(v) && Number.isSafeInteger(Number(v)) && Number(v) <= 9_007_199_254_740_991;
const generation = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v >= 1 && v <= 4_294_967_295;
const operationName = (v: unknown): v is LibraryOperation => typeof v === 'string' && libraryOperations.includes(v as LibraryOperation);
const payloadState = (v: unknown): v is LibraryHistoryPayloadState => v === 'none' || v === 'full' || v === 'digest' || v === 'redacted';
const recordOperation = (v: unknown): v is LibraryRecordOperation => v === 'record-create' || v === 'record-update' || v === 'record-delete' || v === 'record-transfer';
const commandText = (v: unknown): v is string => typeof v === 'string' && /^owner-library-[0-9a-f]{32}$/.test(v);
const commandPhase = (v: unknown): v is LibraryCommandPhase => v === 'accepted' || v === 'started' || v === 'succeeded' || v === 'rejected' || v === 'unconfirmed';
function checkHistoryQuery(input: LibraryHistoryQuery): void {
  if (!text(input.hostId, 128) || !profileId(input.profileId) || !generation(input.profileGeneration) ||
    !Number.isSafeInteger(input.limit) || input.limit < 1 || input.limit > 50 ||
    (input.before !== undefined && !historyCursor(input.before))) invalid();
}
function historyPayload(entry: Record<string, unknown>, prefix: 'before' | 'after', kind: AutomationKind, recordId: string): { payload?: AutomationRecord; digest?: string } {
  const state = entry[`${prefix}PayloadState`];
  const hasPayload = Object.hasOwn(entry, prefix);
  const hasDigest = Object.hasOwn(entry, `${prefix}Digest`);
  if (!payloadState(state)) invalid();
  if (state === 'none') {
    if (hasPayload || hasDigest) invalid();
    return {};
  }
  const digestValue = entry[`${prefix}Digest`];
  if (!hasDigest) return invalid();
  if (!digest(digestValue)) return invalid();
  if (state === 'full') {
    if (!hasPayload) invalid();
    try { assertRecord(entry[prefix], kind, recordId); } catch { invalid(); }
    if (new TextEncoder().encode(JSON.stringify(entry[prefix])).length > 256 * 1024) invalid();
    return { payload: entry[prefix] as AutomationRecord, digest: digestValue };
  }
  if (hasPayload) invalid();
  return { digest: digestValue };
}
function parseHistoryEntry(row: unknown, input: LibraryHistoryQuery, previous: number): { entry: LibraryHistoryEntry; id: number } {
  if (!exactWithOptional(row, [
    'historyId', 'hostId', 'commandId', 'libraryRevision', 'groupId', 'parentOperation', 'operation', 'profileId', 'profileGeneration',
    'recordKind', 'recordId', 'recordRevision', 'beforeOwnerProfileId', 'afterOwnerProfileId', 'beforePayloadState', 'afterPayloadState', 'createdAt',
  ], ['before', 'beforeDigest', 'after', 'afterDigest', 'actorPrincipalId', 'actorSessionId'])) return invalid();
  const historyId = row.historyId;
  const beforeOwnerProfileId = row.beforeOwnerProfileId;
  const afterOwnerProfileId = row.afterOwnerProfileId;
  const beforePayloadState = row.beforePayloadState;
  const afterPayloadState = row.afterPayloadState;
  const actorPrincipalId = row.actorPrincipalId;
  const actorSessionId = row.actorSessionId;
  if (!historyCursor(historyId) || Number(historyId) >= previous ||
      row.hostId !== input.hostId || row.profileId !== input.profileId || row.profileGeneration !== input.profileGeneration ||
      !commandText(row.commandId) || row.groupId !== row.commandId ||
      !validRevision(row.libraryRevision) || !validRevision(row.recordRevision) || !operationName(row.parentOperation) || !recordOperation(row.operation) ||
      !payloadState(beforePayloadState) || !payloadState(afterPayloadState) ||
      (beforeOwnerProfileId !== null && !profileId(beforeOwnerProfileId)) ||
      (afterOwnerProfileId !== null && !profileId(afterOwnerProfileId)) ||
      (actorPrincipalId !== undefined && !id(actorPrincipalId)) || (actorSessionId !== undefined && !id(actorSessionId)) ||
      (row.recordKind !== 'action' && row.recordKind !== 'event') || !id(row.recordId) || !time(row.createdAt)) return invalid();
  const before = historyPayload(row, 'before', row.recordKind, row.recordId);
  const after = historyPayload(row, 'after', row.recordKind, row.recordId);
  const entry: LibraryHistoryEntry = {
    historyId, hostId: input.hostId, commandId: row.commandId, libraryRevision: row.libraryRevision, groupId: row.commandId,
    parentOperation: row.parentOperation, operation: row.operation, profileId: input.profileId, profileGeneration: input.profileGeneration,
    recordKind: row.recordKind, recordId: row.recordId, recordRevision: row.recordRevision,
    beforeOwnerProfileId, afterOwnerProfileId, beforePayloadState, afterPayloadState, createdAt: row.createdAt,
  };
  if (before.payload !== undefined) entry.before = before.payload;
  if (before.digest !== undefined) entry.beforeDigest = before.digest;
  if (after.payload !== undefined) entry.after = after.payload;
  if (after.digest !== undefined) entry.afterDigest = after.digest;
  if (actorPrincipalId !== undefined) entry.actorPrincipalId = actorPrincipalId;
  if (actorSessionId !== undefined) entry.actorSessionId = actorSessionId;
  return { entry, id: Number(historyId) };
}
export function parseLibraryHistoryPage(v: unknown, input: LibraryHistoryQuery): LibraryHistoryPage {
  checkHistoryQuery(input);
  if (!exactWithOptional(v, ['hostId', 'profileId', 'profileGeneration', 'reviewedHistoryId', 'items', 'truncated'], ['nextBefore']) ||
    v.hostId !== input.hostId || v.profileId !== input.profileId || v.profileGeneration !== input.profileGeneration ||
    (v.reviewedHistoryId !== '0' && !historyCursor(v.reviewedHistoryId)) || typeof v.truncated !== 'boolean' ||
    !Array.isArray(v.items) || v.items.length > input.limit) return invalid();
  const nextBefore = v.nextBefore;
  if (nextBefore !== undefined && (!historyCursor(nextBefore) || v.items.length === 0 || nextBefore !== propertyOfLast(v.items))) return invalid();
  let previous = Number.MAX_SAFE_INTEGER;
  const items: LibraryHistoryEntry[] = [];
  for (const row of v.items) {
    const parsed = parseHistoryEntry(row, input, previous);
    items.push(parsed.entry);
    previous = parsed.id;
  }
  return {
    hostId: input.hostId, profileId: input.profileId, profileGeneration: input.profileGeneration,
    reviewedHistoryId: v.reviewedHistoryId, items, truncated: v.truncated,
    ...(nextBefore !== undefined ? { nextBefore } : {}),
  };
}
function propertyOfLast(items: unknown[]): unknown {
  const last = items.at(-1);
  return object(last) ? last.historyId : undefined;
}
export function parseLibraryProfileReviewState(v: unknown, input: LibraryProfileReview): LibraryProfileReviewState {
  if (!text(input.hostId, 128) || !profileId(input.profileId) || !generation(input.profileGeneration)) invalid();
  if (!exactWithOptional(v, ['hostId', 'profileId', 'profileGeneration', 'reviewedHistoryId', 'updatedAt']) ||
    v.hostId !== input.hostId || v.profileId !== input.profileId || v.profileGeneration !== input.profileGeneration ||
    (v.reviewedHistoryId !== '0' && !historyCursor(v.reviewedHistoryId)) || !time(v.updatedAt)) return invalid();
  return { hostId: input.hostId, profileId: input.profileId, profileGeneration: input.profileGeneration,
    reviewedHistoryId: v.reviewedHistoryId, updatedAt: v.updatedAt };
}

export function parseLibrarySnapshot(v: unknown): LibrarySnapshot {
  if (!exact(v, ['hostId', 'hostInstanceId', 'revision', 'definitionDigest', 'profileGenerations', 'catalog', 'definitions', 'resourceVersions']) ||
    !text(v.hostId) || !text(v.hostInstanceId) || !validRevision(v.revision) || !digest(v.definitionDigest) ||
    !exact(v.catalog, ['packs', 'activeId', 'templates']) || !Array.isArray(v.catalog.packs) || !Array.isArray(v.catalog.templates) || !profileId(v.catalog.activeId) ||
    !object(v.profileGenerations) || !object(v.definitions) || !Array.isArray(v.definitions.actions) || !Array.isArray(v.definitions.events) || !Array.isArray(v.definitions.plugins) || !Array.isArray(v.definitions.actionTypes)) return invalid();
  const packs: ProfilePack[] = [];
  const profiles = new Set<string>();
  const members = new Set<string>();
  for (const pack of v.catalog.packs) {
    if (!exact(pack, ['id', 'name', 'description', 'eventIds', 'actionIds']) || !profileId(pack.id) || pack.id === 'default' || profiles.has(pack.id) ||
      typeof pack.name !== 'string' || !pack.name.trim() || typeof pack.description !== 'string' || !Array.isArray(pack.eventIds) || !Array.isArray(pack.actionIds)) return invalid();
    profiles.add(pack.id);
    const eventIds: string[] = [];
    const actionIds: string[] = [];
    for (const member of pack.eventIds) {
      if (!id(member) || members.has(`event:${member}`)) return invalid();
      members.add(`event:${member}`); eventIds.push(member);
    }
    for (const member of pack.actionIds) {
      if (!id(member) || members.has(`action:${member}`)) return invalid();
      members.add(`action:${member}`); actionIds.push(member);
    }
    packs.push({ id: pack.id, name: pack.name, description: pack.description, eventIds, actionIds });
  }
  if (v.catalog.activeId !== 'default' && !profiles.has(v.catalog.activeId)) return invalid();
  const profileGenerations: Record<string, number> = {};
  const generations = Object.entries(v.profileGenerations);
  if (generations.length !== profiles.size + 1 || v.profileGenerations.default !== 1) return invalid();
  for (const [profile, generation] of generations) {
    if (!profileId(profile) || typeof generation !== 'number' || !Number.isSafeInteger(generation) || generation < 1 || generation > 4_294_967_295) return invalid();
    if (profile !== 'default' && !profiles.has(profile)) return invalid();
    profileGenerations[profile] = generation;
  }
  const templateIds = new Set<string>();
  for (const template of v.catalog.templates) {
    if (!templateValue(template) || !profileId(template.id) || templateIds.has(template.id)) return invalid();
    templateIds.add(template.id);
  }
  const versions = parseVersions(v.resourceVersions, false);
  const available = new Map(versions.map((version) => [`${version.scope}:${version.id}`, version.revision]));
  let count = 0;
  for (const [kind, records] of [['action', v.definitions.actions], ['event', v.definitions.events]] as const) {
    const ids = new Set<string>();
    for (const record of records) {
      if (!object(record) || !id(record.id) || ids.has(record.id)) return invalid();
      assertRecord(record, kind, record.id);
      if (!available.get(`${kind}:${record.id}`) || available.get(`${kind}:${record.id}`) === '0') return invalid();
      ids.add(record.id); ++count;
    }
  }
  if (count !== versions.length) return invalid();
  if (!sourceNumbersSafe(v.definitions)) throw new ControlCallError('source_precision', 'The saved library contains integers this browser cannot display exactly.');
  if (libraryDefinitionDigest({ actions: v.definitions.actions, events: v.definitions.events }, versions) !== v.definitionDigest) return invalid();
  return {
    hostId: v.hostId, hostInstanceId: v.hostInstanceId, revision: v.revision, definitionDigest: v.definitionDigest,
    profileGenerations,
    catalog: {
      packs, activeId: v.catalog.activeId,
      // Templates stay raw: the catalog round-trips user source, and consumers
      // normalize through parseRuleTemplate at the point of use.
      templates: v.catalog.templates as unknown as RuleTemplate[],
    },
    // The host owns the BehaviorSnapshot contract; the envelope pins record
    // identity and the definition digest but does not re-validate plugin pages.
    definitions: v.definitions as unknown as BehaviorSnapshot,
    resourceVersions: versions,
  };
}
export function checkLibraryMutation(mutation: LibraryMutation): LibraryMutation {
  if (!sourceNumbersSafe(mutation)) throw new ControlCallError('unsafe_source', 'This browser cannot write source containing integers outside its exact range.');
  const cloned = JSON.parse(JSON.stringify(mutation)) as LibraryMutation;
  if (!libraryOperations.includes(cloned.operation) || new TextEncoder().encode(JSON.stringify(cloned)).length > 8 * 1024 * 1024) throw new ControlCallError('too_large', 'The library change exceeds its bounded request size.');
  const fail = (): never => { throw new ControlCallError('invalid_params', 'Invalid reviewed library change.'); };
  const required = {
    'create-profile': ['operation', 'id', 'name', 'description'], 'switch-profile': ['operation', 'id'], 'delete-profile': ['operation', 'id'],
    'rename-profile': ['operation', 'id', 'name'],
    'apply-template': ['operation', 'entry', 'profileId'], 'import-profile': ['operation', 'profile', 'entries'],
    'save-record': ['operation', 'kind', 'record', 'profileId'],
    'delete-record': ['operation', 'kind', 'id'], 'assign-record': ['operation', 'kind', 'id', 'profileId'],
    'reset-profile': ['operation', 'profileId', 'profileGeneration'], 'import-templates': ['operation', 'templates'], 'delete-template': ['operation', 'id'],
  }[cloned.operation];
  const optional = cloned.operation === 'apply-template' ? ['additionalEntries', 'templates'] : cloned.operation === 'import-profile' ? ['templates'] : cloned.operation === 'reset-profile' ? ['kind', 'recordId'] : [];
  if (!required.every((key) => Object.hasOwn(cloned, key)) || Object.keys(cloned).some((key) => !required.includes(key) && !optional.includes(key))) fail();
  if ('id' in cloned && (cloned.operation === 'assign-record' || cloned.operation === 'delete-record' ? !id(cloned.id) : !profileId(cloned.id))) fail();
  if ('profileId' in cloned && !profileId(cloned.profileId)) fail();
  if ((cloned.operation === 'assign-record' || cloned.operation === 'save-record' || cloned.operation === 'delete-record') && !['action', 'event'].includes(cloned.kind)) fail();
  if (cloned.operation === 'reset-profile') {
    if (!Number.isSafeInteger(cloned.profileGeneration) || cloned.profileGeneration < 1 || cloned.profileGeneration > 4_294_967_295) fail();
    if (cloned.recordId !== undefined && cloned.kind === undefined) fail();
    if (cloned.kind !== undefined && (!['action', 'event'].includes(cloned.kind) || (cloned.recordId !== undefined && !id(cloned.recordId)))) fail();
  }
  if (cloned.operation === 'rename-profile' &&
    (cloned.id === 'default' || typeof cloned.name !== 'string' || !rustTrim(cloned.name) || Array.from(cloned.name).length > 80)) fail();
  const descriptor = cloned.operation === 'create-profile' ? cloned : cloned.operation === 'import-profile' ? cloned.profile : null;
  if (descriptor && (!profileId(descriptor.id) || descriptor.id === 'default' || typeof descriptor.name !== 'string' || !rustTrim(descriptor.name) || Array.from(descriptor.name).length > 80 || typeof descriptor.description !== 'string' || Array.from(descriptor.description).length > 500)) fail();
  if (cloned.operation === 'import-profile' && (!exact(cloned.profile, ['id', 'name', 'description']) || !Array.isArray(cloned.entries))) fail();
  if (cloned.operation === 'apply-template' && cloned.additionalEntries !== undefined && (!Array.isArray(cloned.additionalEntries) || cloned.additionalEntries.length > 31)) fail();
  const source = (record: unknown): void => {
    const pending = [{ value: record, depth: 0 }]; let nodes = 0;
    while (pending.length) {
      const next = pending.pop();
      if (next === undefined) break;
      if (next.depth > 64 || ++nodes > 65_536) fail();
      if (next.value && typeof next.value === 'object') for (const value of Object.values(next.value)) pending.push({ value, depth: next.depth + 1 });
    }
    if (new TextEncoder().encode(JSON.stringify(record)).length > 256 * 1024) throw new ControlCallError('too_large', 'A source record exceeds its bounded size.');
  };
  if (cloned.operation === 'save-record') {
    source(cloned.record);
    if (!object(cloned.record) || !id(cloned.record.id) || typeof cloned.record.name !== 'string' || !rustTrim(cloned.record.name) ||
        typeof cloned.record.enabled !== 'boolean') fail();
    try { assertRecord(cloned.record, cloned.kind, cloned.record.id); } catch { fail(); }
  }
  const entries = cloned.operation === 'apply-template' ? [cloned.entry, ...(cloned.additionalEntries ?? [])] : cloned.operation === 'import-profile' ? cloned.entries : [];
  let records = 0; const seen = new Set<string>();
  for (const entry of entries) {
    if (!exact(entry, ['actions', 'event']) || !Array.isArray(entry.actions) || entry.actions.length < 1 || entry.actions.length > 8) fail();
    for (const [kind, rows] of [['action', entry.actions], ['event', [entry.event]]] as const) for (const record of rows) {
      source(record);
      if (!object(record) || !id(record.id) || typeof record.name !== 'string' || !rustTrim(record.name) || typeof record.enabled !== 'boolean' || seen.has(`${kind}:${record.id}`) || ++records > 512) fail();
      assertRecord(record, kind, record.id); seen.add(`${kind}:${record.id}`);
    }
    if (stableLibraryJson(entry.event.actionIds) !== stableLibraryJson(entry.actions.map((action) => action.id))) fail();
  }
  if (entries.length > 32 || cloned.operation === 'import-profile' && entries.length === 0) fail();
  const templates = cloned.operation === 'import-templates' || cloned.operation === 'import-profile' || cloned.operation === 'apply-template' ? cloned.templates : undefined;
  if (templates !== undefined) {
    if (!Array.isArray(templates) || templates.length > 128 || cloned.operation === 'import-templates' && templates.length === 0) fail();
    templates.forEach((template) => { if (!templateValue(template)) fail(); source(template); });
  }
  return cloned;
}
export function parseLibraryCommandEvent(v: unknown): LibraryCommandStatus {
  if (!exact(v, ['command'])) return invalid();
  const command = v.command;
  const baseKeys = ['hostId', 'hostInstanceId', 'commandId', 'operation', 'target', 'phase'];
  if (!(exact(command, baseKeys) || exact(command, [...baseKeys, 'errorCode']) || exact(command, [...baseKeys, 'revision']) ||
    exact(command, [...baseKeys, 'errorCode', 'revision'])) || !text(command.hostId) || !text(command.hostInstanceId) ||
    !commandText(command.commandId) || !operationName(command.operation) || !targetId(command.target, command.operation) ||
    !commandPhase(command.phase)) return invalid();
  if (command.errorCode !== undefined && !text(command.errorCode, 128)) return invalid();
  if (command.revision !== undefined && !validRevision(command.revision)) return invalid();
  const status: LibraryCommandStatus = { hostId: command.hostId, hostInstanceId: command.hostInstanceId, commandId: command.commandId,
    operation: command.operation, target: command.target, phase: command.phase };
  if (command.errorCode !== undefined) status.errorCode = command.errorCode;
  if (command.revision !== undefined) status.revision = command.revision;
  return status;
}
export function parseLibrarySubmission(v: unknown, mutation: LibraryMutation, context: LibrarySnapshot): LibrarySubmission {
  if (!exact(v, ['state', 'acknowledgement'])) return invalid();
  const state = parseLibraryState(v.state);
  if (!sameLibraryHost(context, state)) return invalid();
  const selected = state.pending ?? state.recent[0]?.intent;
  if (!selected || selected.operation !== mutation.operation || selected.target !== libraryTarget(mutation) ||
    selected.expectedRevision !== context.revision || selected.definitionDigest !== context.definitionDigest ||
    selected.hostInstanceId !== context.hostInstanceId ||
    selected.commandHash !== libraryCommandHash(mutation, context, selected.provenance ?? null)) return invalid();
  if (v.acknowledgement === null) return { state, acknowledgement: null };
  const a = v.acknowledgement; const result = state.recent[0];
  if (!result || result.outcome !== 'succeeded' || !result.receipt || state.pending || result.intent.operation !== mutation.operation || result.intent.target !== libraryTarget(mutation) ||
    result.intent.expectedRevision !== context.revision || result.intent.definitionDigest !== context.definitionDigest || result.intent.commandHash !== libraryCommandHash(mutation, context, result.intent.provenance ?? null) || result.intent.hostInstanceId !== context.hostInstanceId ||
    !exact(a, ['value', 'resourceVersions', 'command', 'hostInstanceId']) || a.hostInstanceId !== context.hostInstanceId ||
    !exact(a.command, ['commandId', 'state', 'resource', 'committedAt']) || a.command.commandId !== result.intent.commandId || a.command.state !== 'succeeded' || !time(a.command.committedAt) || a.command.committedAt === 0 ||
    !exact(a.command.resource, ['kind', 'scope', 'id']) || a.command.resource.kind !== 'automation' || a.command.resource.scope !== 'library' || a.command.resource.id !== 'catalog' ||
    stableLibraryJson(a.value) !== stableLibraryJson(result.receipt)) return invalid();
  const versions = parseVersions(a.resourceVersions, true);
  if (versions.length !== result.receipt.affectedResources || versions.find((version) => version.scope === 'library')?.revision !== result.receipt.revision || libraryDigest(versions) !== result.receipt.versionsDigest) return invalid();
  return { state, acknowledgement: {
    value: result.receipt,
    resourceVersions: versions,
    command: { commandId: result.intent.commandId, state: 'succeeded', resource: { kind: 'automation', scope: 'library', id: 'catalog' }, committedAt: a.command.committedAt },
    hostInstanceId: context.hostInstanceId,
  } };
}
