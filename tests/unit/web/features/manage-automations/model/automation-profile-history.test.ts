import { describe, expect, it } from 'vitest';
import { liveAction } from '../../../../support/automation.ts';
import { FIXTURE_ID } from '../../../../../shared/index.ts';
import { decodeScopedChangeId, encodeScopedChangeId, netProfileHistoryChanges, readRecentProfileHistory, readUnreviewedProfileHistory, type AutomationProfileScope } from '@/features/manage-automations/model/automation-profile-history.ts';
import type { LibraryHistoryEntry, LibraryHistoryPage } from '@/entities/rule-template/model/library-contracts.ts';
import type { AutomationRecord } from '@/entities/automation/model/record-versions.ts';

const scope: AutomationProfileScope = {
  hostId: FIXTURE_ID.hostA,
  profileId: 'stage',
  profileGeneration: 2,
  profileName: 'Stage',
};

function row(input: {
  historyId: string;
  recordId?: string;
  before?: AutomationRecord;
  after?: AutomationRecord;
  beforeOwner?: string | null;
  afterOwner?: string | null;
  commandId?: string;
}): LibraryHistoryEntry {
  const recordId = input.recordId ?? 'action-a';
  const commandId = input.commandId ?? `owner-library-${'a'.repeat(32)}`;
  return {
    historyId: input.historyId,
    hostId: scope.hostId,
    commandId,
    libraryRevision: input.historyId,
    groupId: commandId,
    parentOperation: 'save-record',
    operation: 'record-update',
    profileId: scope.profileId,
    profileGeneration: scope.profileGeneration,
    recordKind: 'action',
    recordId,
    recordRevision: input.historyId,
    beforeOwnerProfileId: input.beforeOwner === undefined ? 'stage' : input.beforeOwner,
    afterOwnerProfileId: input.afterOwner === undefined ? 'stage' : input.afterOwner,
    beforePayloadState: input.before === undefined ? 'none' : 'full',
    ...(input.before === undefined ? {} : { before: input.before, beforeDigest: 'a'.repeat(64) }),
    afterPayloadState: input.after === undefined ? 'none' : 'full',
    ...(input.after === undefined ? {} : { after: input.after, afterDigest: 'b'.repeat(64) }),
    createdAt: 20,
  };
}

describe('automation profile history model', () => {
  it('reads rows newest-first by page and returns them oldest-first only after the watermark', async () => {
    const calls: Array<string | undefined> = [];
    const pages: LibraryHistoryPage[] = [
      {
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        reviewedHistoryId: '2',
        items: [row({ historyId: '5' }), row({ historyId: '4' })],
        nextBefore: '4',
        truncated: false,
      },
      {
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        reviewedHistoryId: '2',
        items: [row({ historyId: '3' }), row({ historyId: '2' })],
        truncated: false,
      },
    ];
    const rows = await readUnreviewedProfileHistory(async (input) => {
      calls.push(input.before);
      const next = pages.shift();
      if (!next) throw new Error('unexpected page');
      return next;
    }, scope, 'action');
    expect(calls).toEqual([undefined, '4']);
    expect(rows.map((entry) => entry.historyId)).toEqual(['3', '4', '5']);
  });

  it('collapses creation, update, deletion and transfer rows into net scoped changes', () => {
    const original = liveAction({ id: 'action-a', name: 'Original' });
    const modified = { ...original, name: 'Modified' };
    const created = liveAction({ id: 'action-created', name: 'Created' });
    const changes = netProfileHistoryChanges([
      row({ historyId: '2', recordId: 'action-created', before: undefined, after: created, beforeOwner: null, afterOwner: 'stage' }),
      row({ historyId: '3', before: original, after: modified }),
      row({ historyId: '4', before: modified, after: modified, beforeOwner: 'stage', afterOwner: 'other' }),
      row({ historyId: '5', recordId: 'action-deleted', before: original, after: undefined, beforeOwner: 'stage', afterOwner: null }),
    ], scope, 'action');
    expect(changes.map((change) => [change.recordId, change.status])).toEqual([
      ['action-a', 'modified'],
      ['action-created', 'added'],
      ['action-deleted', 'deleted'],
    ]);
    const transferred = changes.find((change) => change.recordId === 'action-a');
    expect(transferred?.beforeOwnerProfileId).toBe('stage');
    expect(transferred?.afterOwnerProfileId).toBe('other');
    expect(transferred?.before).toMatchObject({ name: 'Original' });
  });

  it('omits rows whose first before and last after are the same', () => {
    const record = liveAction({ id: 'action-a', name: 'Same' });
    const changes = netProfileHistoryChanges([
      row({ historyId: '2', before: record, after: { ...record, name: 'Temporary' } }),
      row({ historyId: '3', before: { ...record, name: 'Temporary' }, after: record }),
    ], scope, 'action');
    expect(changes).toEqual([]);
  });

  it('encodes scoped ids without ambiguity and rejects malformed values', () => {
    const encoded = encodeScopedChangeId('profile/with slash', 'record:with-colon');
    expect(decodeScopedChangeId(encoded)).toEqual({ profileId: 'profile/with slash', recordId: 'record:with-colon' });
    expect(decodeScopedChangeId('malformed')).toBeNull();
  });

  it('pins pagination to the first watermark and bounds recent scans across filtered rows', async () => {
    const watermarkPages: LibraryHistoryPage[] = [
      {
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        reviewedHistoryId: '2',
        items: [row({ historyId: '5' }), row({ historyId: '4' })],
        nextBefore: '4',
        truncated: false,
      },
      {
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        reviewedHistoryId: '4',
        items: [row({ historyId: '3' }), row({ historyId: '2' })],
        truncated: false,
      },
    ];
    const rows = await readUnreviewedProfileHistory(async () => {
      const next = watermarkPages.shift();
      if (!next) throw new Error('unexpected page');
      return next;
    }, scope, 'action');
    expect(rows.map((entry) => entry.historyId)).toEqual(['3', '4', '5']);

    let recentCalls = 0;
    const recent = await readRecentProfileHistory(async () => {
      recentCalls += 1;
      return {
        hostId: scope.hostId,
        profileId: scope.profileId,
        profileGeneration: scope.profileGeneration,
        reviewedHistoryId: '0',
        items: Array.from({ length: 50 }, (_, index) => ({ ...row({ historyId: String(100 - index) }), recordKind: 'event' as const })),
        nextBefore: '50',
        truncated: false,
      };
    }, scope, 'action', 100);
    expect(recent).toEqual([]);
    expect(recentCalls).toBe(2);
  });

});
