import type { LibraryMutation, LibrarySnapshot } from './library-contracts.ts';
import { resolvedPacks } from '../lib/rule-profiles.ts';
import type { AutomationRecord } from '@/entities/automation/model/record-versions.ts';

export interface LibraryPreviewRow { kind: 'action' | 'event'; name: string; before: AutomationRecord | null; after: AutomationRecord | null }
export function libraryPreview(context: LibrarySnapshot, mutation: LibraryMutation): LibraryPreviewRow[] {
  const records = [...context.definitions.actions.map((record) => ({ kind: 'action' as const, record })), ...context.definitions.events.map((record) => ({ kind: 'event' as const, record }))];
  const packs = resolvedPacks(context.catalog.packs, context.definitions.events.map((r) => r.id), context.definitions.actions.map((r) => r.id));
  if (mutation.operation === 'apply-template' || mutation.operation === 'import-profile') {
    const entries = mutation.operation === 'apply-template' ? [mutation.entry, ...(mutation.additionalEntries ?? [])] : mutation.entries;
    return entries.flatMap<LibraryPreviewRow>((entry) => [...entry.actions.map((record) => ({ kind: 'action' as const, name: record.name, before: null, after: record })), { kind: 'event', name: entry.event.name, before: null, after: entry.event }]);
  }
  if (mutation.operation === 'switch-profile') return switchProfileRows(context, mutation, records);
  if (mutation.operation === 'delete-profile') {
    const target = packs.find((pack) => pack.id === mutation.id);
    const actions = new Set(target?.actionIds ?? []); const events = new Set(target?.eventIds ?? []);
    return records.flatMap<LibraryPreviewRow>(({ kind, record }) => {
      if ((kind === 'action' ? actions : events).has(record.id)) return [{ kind, name: record.name, before: record, after: null }];
      if (kind === 'event' && 'actionIds' in record && record.actionIds.some((id) => actions.has(id))) return [{ kind, name: record.name, before: record, after: { ...record, actionIds: record.actionIds.filter((id) => !actions.has(id)) } }];
      return [];
    });
  }
  if (mutation.operation === 'save-record') {
    const before = records.find(({ kind, record }) => kind === mutation.kind && record.id === mutation.record.id)?.record ?? null;
    return [{ kind: mutation.kind, name: mutation.record.name, before, after: mutation.record }];
  }
  if (mutation.operation === 'delete-record') {
    return records.filter(({ kind, record }) => kind === mutation.kind && record.id === mutation.id)
      .map(({ kind, record }) => ({ kind, name: record.name, before: record, after: null }));
  }
  if (mutation.operation === 'assign-record') return records.filter(({ kind, record }) => kind === mutation.kind && record.id === mutation.id).map(({ kind, record }) => ({ kind, name: record.name, before: record, after: record }));
  return [];
}

type LibraryRecordEntry = { kind: 'action' | 'event'; record: AutomationRecord };

/** Profile-to-profile membership diff for a switch: one row per record whose
 * membership flips between the active profile and the target AND whose
 * runtime state would actually change. Records owned by neither profile
 * never appear, and rows whose activation would not move are dropped too —
 * a member of the leaving profile that is already disabled is not a change
 * worth reviewing. The review then answers exactly "what is the difference
 * between the two profiles" instead of listing every saved record with
 * mechanical enablement noise. */
function switchProfileRows(
  context: LibrarySnapshot,
  mutation: LibraryMutation & { operation: 'switch-profile' },
  records: LibraryRecordEntry[],
): LibraryPreviewRow[] {
  const packs = resolvedPacks(context.catalog.packs, context.definitions.events.map((r) => r.id), context.definitions.actions.map((r) => r.id));
  const source = packs.find((pack) => pack.id === context.catalog.activeId);
  const target = packs.find((pack) => pack.id === mutation.id);
  const rows: LibraryPreviewRow[] = [];
  for (const { kind, record } of records) {
    const key = kind === 'action' ? 'actionIds' : 'eventIds';
    const inSource = source?.[key].includes(record.id) ?? false;
    const inTarget = target?.[key].includes(record.id) ?? false;
    if (inSource === inTarget) continue;
    const after = { ...record, enabled: inTarget };
    if (record.enabled === after.enabled) continue;
    rows.push({ kind, name: record.name, before: record, after });
  }
  return rows;
}

export function libraryCanSkipReview(context: LibrarySnapshot, mutation: LibraryMutation): boolean {
  if (mutation.operation === 'create-profile') return true;
  // Renaming touches only the display name: no record, membership or
  // enablement can move, so there is nothing meaningful to review.
  if (mutation.operation === 'rename-profile') return true;
  if (mutation.operation !== 'switch-profile') return false;
  return libraryPreview(context, mutation).every((row) => row.before?.enabled === row.after?.enabled);
}

/** Compare the original frozen targets with current bodies, including absent
 * creates/deletes. A fresh plan would lose the old profile's deleted members. */
export function libraryCurrentPreview(original: LibrarySnapshot, current: LibrarySnapshot, mutation: LibraryMutation): LibraryPreviewRow[] {
  // A switch review answers "what changes if I confirm now": the diff is
  // rebuilt entirely from the current memberships and record bodies, so a
  // host that moved since the draft shows the diff it would actually apply.
  if (mutation.operation === 'switch-profile') {
    const entries: LibraryRecordEntry[] = [...current.definitions.actions.map((record) => ({ kind: 'action' as const, record })), ...current.definitions.events.map((record) => ({ kind: 'event' as const, record }))];
    return switchProfileRows(current, mutation, entries);
  }
  const plan = libraryPreview(original, mutation);
  const records = new Map<string, AutomationRecord>([...current.definitions.actions.map((record) => [`action:${record.id}`, record] as const), ...current.definitions.events.map((record) => [`event:${record.id}`, record] as const)]);
  return plan.map((row) => {
    const id = row.before?.id ?? row.after!.id; const saved = records.get(`${row.kind}:${id}`) ?? null;
    return { ...row, name: saved?.name ?? row.name, before: saved };
  });
}
