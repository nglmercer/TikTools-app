import { describe, expect, it } from 'vitest';
import { liveAction } from '../../../../support/automation.ts';
import { FIXTURE_ID } from '../../../../../shared/index.ts';
import { parseLibraryHistoryPage, parseLibraryProfileReviewState, type LibraryHistoryQuery, type LibraryProfileReview } from '@/entities/rule-template/model/library-contracts.ts';

const query: LibraryHistoryQuery = {
  hostId: FIXTURE_ID.hostA,
  profileId: 'stage',
  profileGeneration: 2,
  limit: 2,
};
const review: LibraryProfileReview = {
  hostId: FIXTURE_ID.hostA,
  profileId: 'stage',
  profileGeneration: 2,
};

function row(historyId: string) {
  const record = liveAction({ id: 'action-a', name: 'Action A' });
  const commandId = `owner-library-${'a'.repeat(32)}`;
  return {
    historyId,
    hostId: FIXTURE_ID.hostA,
    commandId,
    libraryRevision: '4',
    groupId: commandId,
    parentOperation: 'save-record',
    operation: 'record-update',
    profileId: 'stage',
    profileGeneration: 2,
    recordKind: 'action',
    recordId: 'action-a',
    recordRevision: '3',
    beforeOwnerProfileId: 'stage',
    afterOwnerProfileId: 'stage',
    beforePayloadState: 'full',
    before: record,
    beforeDigest: 'a'.repeat(64),
    afterPayloadState: 'full',
    after: { ...record, name: 'Action B' },
    afterDigest: 'b'.repeat(64),
    actorPrincipalId: 'local-owner',
    actorSessionId: 'local-owner',
    createdAt: 20,
  };
}

function page(items: unknown[] = [row('2')]) {
  return {
    hostId: FIXTURE_ID.hostA,
    profileId: 'stage',
    profileGeneration: 2,
    reviewedHistoryId: '0',
    items,
    truncated: false,
  };
}

describe('library history contracts', () => {
  it('accepts a closed scoped history page in descending order', () => {
    const parsed = parseLibraryHistoryPage(page([row('3'), row('2')]), query);
    expect(parsed.items.map((entry) => entry.historyId)).toEqual(['3', '2']);
  });

  it('rejects foreign scope, malformed payload state and unexpected keys', () => {
    const foreign = page();
    Reflect.set(foreign, 'hostId', 'host-b');
    expect(() => parseLibraryHistoryPage(foreign, query)).toThrow();

    const missingDigest = row('2');
    Reflect.deleteProperty(missingDigest, 'afterDigest');
    expect(() => parseLibraryHistoryPage(page([missingDigest]), query)).toThrow();

    const extra = page();
    Reflect.set(extra, 'source', { private: true });
    expect(() => parseLibraryHistoryPage(extra, query)).toThrow();
  });

  it('rejects ascending rows and cursors that do not name the last row', () => {
    expect(() => parseLibraryHistoryPage(page([row('2'), row('3')]), query)).toThrow();
    const paged = { ...page([row('3'), row('2')]), nextBefore: '3' };
    expect(() => parseLibraryHistoryPage(paged, query)).toThrow();
    expect(parseLibraryHistoryPage({ ...paged, nextBefore: '2' }, query).nextBefore).toBe('2');
  });

  it('binds review acknowledgements to the exact scope', () => {
    const state = {
      hostId: FIXTURE_ID.hostA,
      profileId: 'stage',
      profileGeneration: 2,
      reviewedHistoryId: '3',
      updatedAt: 30,
    };
    expect(parseLibraryProfileReviewState(state, review).reviewedHistoryId).toBe('3');
    expect(() => parseLibraryProfileReviewState({ ...state, profileGeneration: 1 }, review)).toThrow();
    expect(() => parseLibraryProfileReviewState({ ...state, items: [] }, review)).toThrow();
  });
});
