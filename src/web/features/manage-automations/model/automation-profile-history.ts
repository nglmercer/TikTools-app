import { ControlCallError } from '@/shared/api/control-client.ts';
import { jsonEqual } from '@/shared/ui/json/json-diff.ts';
import type { AutomationKind } from '@/entities/automation/model/record-versions.ts';
import type { LibraryHistoryEntry, LibraryHistoryPage, LibraryHistoryPayloadState } from '@/entities/rule-template/model/library-contracts.ts';

/** Exact host/profile/generation scope used by the host-owned history projection. */
export interface AutomationProfileScope {
  hostId: string;
  profileId: string;
  profileGeneration: number;
  profileName: string;
}

export interface AutomationProfileNetChange {
  scope: AutomationProfileScope;
  kind: AutomationKind;
  recordId: string;
  status: 'added' | 'modified' | 'deleted';
  before?: unknown;
  after?: unknown;
  beforeOwnerProfileId: string | null;
  afterOwnerProfileId: string | null;
  valuesHidden: boolean;
  firstHistoryId: string;
  lastHistoryId: string;
  commandIds: string[];
}

export type AutomationHistoryReader = (input: {
  hostId: string;
  profileId: string;
  profileGeneration: number;
  before?: string;
  limit: number;
}) => Promise<LibraryHistoryPage>;

const HISTORY_PAGE_LIMIT = 50;
const HISTORY_PAGE_SCAN_LIMIT = 32;
const scopedNumber = (value: string): number => /^[0-9]+$/.test(value) ? Number(value) : 0;

/** Reads exactly the rows after the scope's review watermark, newest pages first.
 * Scanning is bounded so a corrupt or very large projection cannot make the UI
 * build an unbounded in-memory list. */
export async function readUnreviewedProfileHistory(
  read: AutomationHistoryReader,
  scope: AutomationProfileScope,
  kind: AutomationKind,
): Promise<LibraryHistoryEntry[]> {
  const rows: LibraryHistoryEntry[] = [];
  let before: string | undefined;
  let initialReviewed: number | undefined;
  for (let page = 0; page < HISTORY_PAGE_SCAN_LIMIT; page += 1) {
    const result = await read({
      hostId: scope.hostId,
      profileId: scope.profileId,
      profileGeneration: scope.profileGeneration,
      ...(before ? { before } : {}),
      limit: HISTORY_PAGE_LIMIT,
    });
    if (initialReviewed === undefined) initialReviewed = scopedNumber(result.reviewedHistoryId);
    const reviewed = initialReviewed;
    let reachedReviewed = false;
    for (const row of result.items) {
      if (scopedNumber(row.historyId) <= reviewed) {
        reachedReviewed = true;
        break;
      }
      if (row.recordKind === kind) rows.push(row);
    }
    if (reachedReviewed || !result.nextBefore) return rows.reverse();
    before = result.nextBefore;
  }
  throw new ControlCallError('too_large', 'This profile has too many unreviewed automation history rows.');
}


/** Reads a bounded recent row stream for the operation-history view. Rows stay
 * newest-first because grouping only needs command recency, not net inversion. */
export async function readRecentProfileHistory(
  read: AutomationHistoryReader,
  scope: AutomationProfileScope,
  kind: AutomationKind,
  maxRows = 600,
): Promise<LibraryHistoryEntry[]> {
  const rows: LibraryHistoryEntry[] = [];
  let before: string | undefined;
  const maxPages = Math.max(1, Math.ceil(maxRows / HISTORY_PAGE_LIMIT));
  for (let page = 0; page < maxPages && rows.length < maxRows; page += 1) {
    const result = await read({
      hostId: scope.hostId,
      profileId: scope.profileId,
      profileGeneration: scope.profileGeneration,
      ...(before ? { before } : {}),
      limit: HISTORY_PAGE_LIMIT,
    });
    for (const row of result.items) if (row.recordKind === kind) rows.push(row);
    if (!result.nextBefore) break;
    before = result.nextBefore;
  }
  return rows.slice(0, maxRows);
}

interface EdgePayload {
  state: LibraryHistoryPayloadState;
  payload?: unknown;
  digest?: string;
}

interface NetAccumulation {
  firstBefore: EdgePayload;
  lastAfter: EdgePayload;
  beforeOwner: string | null;
  afterOwner: string | null;
  firstHistoryId: string;
  lastHistoryId: string;
  commandIds: Set<string>;
}

const payloadOf = (entry: LibraryHistoryEntry, edge: 'before' | 'after'): EdgePayload => ({
  state: edge === 'before' ? entry.beforePayloadState : entry.afterPayloadState,
  payload: edge === 'before' ? entry.before : entry.after,
  digest: edge === 'before' ? entry.beforeDigest : entry.afterDigest,
});
const exists = (payload: EdgePayload): boolean => payload.state !== 'none';

function samePayload(left: EdgePayload, right: EdgePayload): boolean {
  if (left.state !== right.state) return false;
  if (left.state === 'none') return true;
  if (left.state === 'full') return jsonEqual(left.payload, right.payload);
  return left.digest === right.digest;
}

/** Collapses a scoped row stream into one net before/after transition per
 * record. Rows are input oldest-first. This is presentation only: reset always
 * rederives the inverse inside the host transaction. */
export function netProfileHistoryChanges(
  rows: readonly LibraryHistoryEntry[],
  scope: AutomationProfileScope,
  kind: AutomationKind,
): AutomationProfileNetChange[] {
  const accumulated = new Map<string, NetAccumulation>();
  for (const row of rows) {
    if (row.recordKind !== kind) continue;
    const current = accumulated.get(row.recordId);
    if (!current) {
      accumulated.set(row.recordId, {
        firstBefore: payloadOf(row, 'before'),
        lastAfter: payloadOf(row, 'after'),
        beforeOwner: row.beforeOwnerProfileId,
        afterOwner: row.afterOwnerProfileId,
        firstHistoryId: row.historyId,
        lastHistoryId: row.historyId,
        commandIds: new Set([row.commandId]),
      });
    } else {
      current.lastAfter = payloadOf(row, 'after');
      current.afterOwner = row.afterOwnerProfileId;
      current.lastHistoryId = row.historyId;
      current.commandIds.add(row.commandId);
    }
  }
  const changes: AutomationProfileNetChange[] = [];
  for (const [recordId, row] of accumulated) {
    const beforeExists = exists(row.firstBefore);
    const afterExists = exists(row.lastAfter);
    const changed = beforeExists !== afterExists || row.beforeOwner !== row.afterOwner || !samePayload(row.firstBefore, row.lastAfter);
    if (!changed) continue;
    changes.push({
      scope,
      kind,
      recordId,
      status: !beforeExists ? 'added' : !afterExists ? 'deleted' : 'modified',
      before: row.firstBefore.state === 'full' ? row.firstBefore.payload : undefined,
      after: row.lastAfter.state === 'full' ? row.lastAfter.payload : undefined,
      beforeOwnerProfileId: row.beforeOwner,
      afterOwnerProfileId: row.afterOwner,
      valuesHidden: row.firstBefore.state !== 'full' && beforeExists || row.lastAfter.state !== 'full' && afterExists,
      firstHistoryId: row.firstHistoryId,
      lastHistoryId: row.lastHistoryId,
      commandIds: [...row.commandIds].sort(),
    });
  }
  return changes.sort((left, right) => left.recordId.localeCompare(right.recordId));
}

export const encodeScopedChangeId = (profileId: string, recordId: string): string =>
  `${encodeURIComponent(profileId)}/${encodeURIComponent(recordId)}`;
export function decodeScopedChangeId(value: string): { profileId: string; recordId: string } | null {
  const slash = value.indexOf('/');
  if (slash <= 0 || slash === value.length - 1) return null;
  try {
    return { profileId: decodeURIComponent(value.slice(0, slash)), recordId: decodeURIComponent(value.slice(slash + 1)) };
  } catch {
    return null;
  }
}
