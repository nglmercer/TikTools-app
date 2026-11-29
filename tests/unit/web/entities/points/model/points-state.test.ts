import { translator } from '@/shared/i18n/test-message.ts';
import { flushPromises } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';

import { createFakeControlClient } from '@/shared/lib/testing/fake-control-client.ts';
import type { ViewerRecord } from '../../../../../../src/shared/messages.ts';
import { defaultPointsConfig } from '../../../../../../src/web/entities/points/model/default-config.ts';
import { createPointsState } from '../../../../../../src/web/entities/points/model/points-state.ts';
import { RPC, TOPIC } from '../../../../../shared/index.ts';

const t = translator();

function viewer(uniqueId: string, points: number): ViewerRecord {
  return {
    uniqueId,
    points,
    level: 1,
    isSubscriber: false,
    totalChats: 0,
    totalCoins: 0,
    totalLikes: 0,
    totalShares: 0,
    firstSeen: 0,
    lastSeen: 0,
  };
}

function stubControl(board: ViewerRecord[]) {
  let interceptor: ((method: string) => unknown) | undefined;
  const fake = createFakeControlClient((method) => {
    const intercepted = interceptor?.(method);
    if (intercepted !== undefined) return intercepted;
    if (method === RPC.pointsLeaderboard) return { viewers: board };
    if (method === RPC.pointsConfigGet) return defaultPointsConfig;
    return Promise.reject(new Error(`unstubbed ${method}`));
  });
  return {
    client: fake.client,
    emit: fake.emitTopic,
    methods: () => fake.calls.map((call) => call.method),
    /** Answers calls itself while set; returning undefined falls through to the board stub. */
    intercept(answer: ((method: string) => unknown) | undefined) {
      interceptor = answer;
    },
  };
}

describe('createPointsState new viewers', () => {
  it('awards for unknown viewers refresh the board so they appear', async () => {
    const board = [viewer('new-user', 5)];
    const control = stubControl(board);
    const points = createPointsState(control.client);
    expect(points.leaderboard.value).toHaveLength(0);

    control.emit(TOPIC.pointsChanged, { uniqueId: 'new-user', delta: 5, totalPoints: 5, level: 1 });
    await flushPromises();

    expect(control.methods()).toContain(RPC.pointsLeaderboard);
    expect(points.leaderboard.value.map((entry) => entry.uniqueId)).toContain('new-user');
  });

  it('awards for known viewers patch locally without a refresh', async () => {
    const control = stubControl([viewer('alice', 10)]);
    const points = createPointsState(control.client);
    await points.refresh();
    const callsBefore = control.methods().length;

    control.emit(TOPIC.pointsChanged, { uniqueId: 'alice', delta: 2, totalPoints: 12, level: 1 });
    await new Promise((resolve) => setTimeout(resolve, 120));

    expect(control.methods()).toHaveLength(callsBefore);
    expect(points.leaderboard.value[0]?.points).toBe(12);
  });

  it('a burst of unknown viewers triggers only one refresh', async () => {
    const control = stubControl([viewer('a', 1), viewer('b', 1)]);
    const points = createPointsState(control.client);

    control.emit(TOPIC.pointsChanged, { uniqueId: 'a', delta: 1, totalPoints: 1, level: 1 });
    control.emit(TOPIC.pointsChanged, { uniqueId: 'b', delta: 1, totalPoints: 1, level: 1 });
    control.emit(TOPIC.pointsChanged, { uniqueId: 'c', delta: 1, totalPoints: 1, level: 1 });
    await flushPromises();

    expect(control.methods().filter((method) => method === RPC.pointsLeaderboard)).toHaveLength(1);
    expect(points.leaderboard.value).toHaveLength(2);
  });
});

it('10k absolute awards produce one board replacement', async () => {
  const control = stubControl([viewer('alice', 10), viewer('bob', 20)]);
  const points = createPointsState(control.client);
  await points.refresh();
  const before = points.leaderboard.value;
  for (let i = 0; i < 10_000; i += 1) {
    control.emit(TOPIC.pointsChanged, { uniqueId: 'alice', delta: 1, totalPoints: i, level: 2 });
  }
  expect(points.leaderboard.value).toBe(before);
  await new Promise((resolve) => setTimeout(resolve, 120));
  expect(points.leaderboard.value).not.toBe(before);
  expect(points.leaderboard.value[0]?.points).toBe(9_999);
  expect(control.methods().filter((method) => method === RPC.pointsLeaderboard)).toHaveLength(1);
  points.dispose();
});

it('dispose cancels pending award commits', async () => {
  const control = stubControl([viewer('alice', 10)]);
  const points = createPointsState(control.client);
  await points.refresh();
  const before = points.leaderboard.value;
  control.emit(TOPIC.pointsChanged, { uniqueId: 'alice', totalPoints: 12, level: 1 });
  points.dispose();
  await new Promise((resolve) => setTimeout(resolve, 120));
  expect(points.leaderboard.value).toBe(before);
});

it('an in-flight snapshot preserves awards committed after the request began', async () => {
  const control = stubControl([viewer('alice', 10)]);
  const points = createPointsState(control.client);
  await points.refresh();
  let resolveBoard!: (value: unknown) => void;
  control.intercept((method) => method === RPC.pointsLeaderboard
    ? new Promise((resolve) => { resolveBoard = resolve; })
    : undefined);
  const refreshing = points.refresh();
  control.emit(TOPIC.pointsChanged, { uniqueId: 'alice', totalPoints: 25, level: 2 });
  await new Promise((resolve) => setTimeout(resolve, 120));
  resolveBoard({ viewers: [viewer('alice', 10)] });
  await refreshing;
  expect(points.leaderboard.value[0]?.points).toBe(25);
  points.dispose();
});

it('native board snapshots supersede slow board RPCs while config refresh still completes', async () => {
  const control = stubControl([viewer('alice', 10)]);
  let resolveBoard!: (value: unknown) => void;
  control.intercept((method) => {
    if (method === RPC.pointsConfigGet) return { ...defaultPointsConfig, currencyName: t('feed.profile.stats.coins') };
    if (method === RPC.pointsLeaderboard) return new Promise((resolve) => { resolveBoard = resolve; });
    return undefined;
  });
  const points = createPointsState(control.client);
  const refreshing = points.refresh();
  control.emit('ui.points.snapshot', { viewers: [viewer('alice', 25)] });
  resolveBoard({ viewers: [viewer('alice', 10)] });
  await refreshing;
  expect(points.leaderboard.value[0]?.points).toBe(25);
  expect(points.pointsConfig.value.currencyName).toBe(t('feed.profile.stats.coins'));
  points.dispose();
});

it('clears a previous failure once a refresh succeeds', async () => {
  const control = stubControl([viewer('alice', 10)]);
  control.intercept((method) => method === RPC.pointsLeaderboard ? Promise.reject(new Error('host down')) : undefined);
  const points = createPointsState(control.client);
  await points.refresh();
  expect(points.error.value).toBe('host down');
  control.intercept(undefined);
  await points.refresh();
  expect(points.error.value).toBeNull();
  points.dispose();
});
