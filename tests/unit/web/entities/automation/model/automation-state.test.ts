import { flushPromises } from '@vue/test-utils';
import { describe, expect, test } from 'vitest';

import type { HostMessage } from '../../../../../../src/shared/messages.ts';
import type { ControlClient } from '@/shared/api/control-client.ts';
import { createFakeControlClient } from '@/shared/lib/testing/fake-control-client.ts';
import { useAutomation } from '../../../../../../src/web/entities/automation/model/automation-state.ts';
import { libraryDefinitionDigest } from '@/entities/rule-template/model/library-contracts.ts';
import { EVENT_KIND, FIXTURE_ID, RPC, TOPIC } from '../../../../../shared/index.ts';

const notStubbed = () => Promise.reject(new Error('not stubbed'));

describe('useAutomation live updates', () => {
  test('legacy behavior-runs push updates runs without refresh', () => {
    const { client, emitPush } = createFakeControlClient(notStubbed);
    const automation = useAutomation(client);
    expect(automation.behaviorRuns.value).toEqual([]);
    const runs = [
      {
        id: 'run-1',
        at: 1,
        status: 'ok' as const,
        actionName: 'Say',
        summary: 'hello',
        durationMs: 1,
        test: false,
        logs: [],
      },
    ];
    emitPush('behavior-runs', { type: 'behavior-runs', runs } satisfies HostMessage);
    expect(automation.behaviorRuns.value).toEqual(runs);
  });

  test('automation.runs.changed topic updates runs without refresh', () => {
    const { client, emitTopic } = createFakeControlClient(notStubbed);
    const automation = useAutomation(client);
    const runs = [
      {
        id: 'run-2',
        at: 2,
        status: 'ok' as const,
        actionName: 'Say',
        summary: 'hi',
        durationMs: 1,
        test: false,
        logs: [],
      },
    ];
    emitTopic('automation.runs.changed', { runs });
    expect(automation.behaviorRuns.value).toEqual(runs);
  });

  test('plugin.event hotkey press records the last event', () => {
    const { client, emitTopic } = createFakeControlClient(notStubbed);
    const automation = useAutomation(client);
    expect(automation.lastHotkeyEvent.value).toBeNull();
    emitTopic(TOPIC.pluginEvent, {
      pluginId: 'hotkeys',
      eventType: EVENT_KIND.hotkeyPressed,
      event: { type: EVENT_KIND.hotkeyPressed, data: { key: 'k', modifiers: 'ctrl', backend: 'rdev' } },
    });
    expect(automation.lastHotkeyEvent.value).toMatchObject({
      key: 'k',
      modifiers: 'ctrl',
      backend: 'rdev',
    });
    // Other plugin events do not touch the hotkey record.
    emitTopic(TOPIC.pluginEvent, {
      pluginId: 'other',
      eventType: 'other.thing',
      event: { type: 'other.thing', data: {} },
    });
    expect(automation.lastHotkeyEvent.value).toMatchObject({ key: 'k' });
  });

  test('plugin.status topic refreshes hotkey status', () => {
    const { client, emitTopic } = createFakeControlClient(notStubbed);
    const automation = useAutomation(client);
    const status = { platform: 'windows', session: 'n/a', backends: [] };
    emitTopic('plugin.status', { status });
    expect(automation.hotkeyStatus.value).toEqual(status);
  });
});

describe('useAutomation fire event', () => {
  function fired(result: unknown): {
    client: ControlClient;
    calls: Array<{
      method: string;
      params: unknown;
    }>;
  } {
    const calls: Array<{
      method: string;
      params: unknown;
    }> = [];
    const { client } = createFakeControlClient((method, params) => {
      calls.push({ method, params });
      if (method === 'automation.fire') return Promise.resolve(result);
      return Promise.reject(new Error(`unexpected call ${method}`));
    });
    return { client, calls };
  }

  const event = {
    schemaVersion: 1 as const,
    id: 'evt-1',
    name: 'Galaxy gate',
    enabled: true,
    trigger: EVENT_KIND.tiktokGift,
    filters: [],
    cooldownMs: 0,
    cooldownScope: 'user' as const,
    actionIds: [],
    runMode: 'all' as const,
  };

  test('fires the trigger and surfaces the outcome as a test-panel entry', async () => {
    const { client, calls } = fired({
      trigger: EVENT_KIND.tiktokGift,
      eventSource: 'live',
      pinned: [],
      matched: 2,
      draftMatched: true,
      status: 'ok',
      summary: 'Fired tiktok.gift: 2 events matched, actions executed.',
      durationMs: 3,
    });
    const automation = useAutomation(client);
    automation.handleFireEvent(event);
    await flushPromises();
    expect(calls).toEqual([
      { method: 'automation.fire', params: { trigger: EVENT_KIND.tiktokGift, record: event } },
    ]);
    expect(automation.behaviorError.value).toBe('');
    expect(automation.behaviorTestRuns.value).toHaveLength(1);
    expect(automation.behaviorTestRuns.value[0]).toMatchObject({
      status: 'ok',
      actionName: 'Galaxy gate',
      summary: 'Fired tiktok.gift: 2 events matched, actions executed.',
      eventSource: 'live',
    });
  });

  test('zero-match fire surfaces as an error entry without touching the error bar', async () => {
    const { client } = fired({
      trigger: EVENT_KIND.tiktokGift,
      eventSource: 'sample',
      pinned: [],
      matched: 0,
      draftMatched: false,
      status: 'error',
      summary: 'Fired tiktok.gift: no enabled event matched.',
      durationMs: 1,
    });
    const automation = useAutomation(client);
    automation.handleFireEvent(event);
    await flushPromises();
    expect(automation.behaviorError.value).toBe('');
    expect(automation.behaviorTestRuns.value[0]).toMatchObject({
      status: 'error',
      error: 'Fired tiktok.gift: no enabled event matched.',
    });
  });

  test('transport failure surfaces in the error bar', async () => {
    const { client } = createFakeControlClient(notStubbed);
    const automation = useAutomation(client);
    automation.handleFireEvent(event);
    await flushPromises();
    expect(automation.behaviorError.value).toBe('not stubbed');
    expect(automation.behaviorTestRuns.value).toEqual([]);
  });
});

describe('useAutomation hotkey access request', () => {
  function stubbed(result: unknown): {
    client: ControlClient;
    calls: string[];
  } {
    const calls: string[] = [];
    const { client } = createFakeControlClient((method) => {
      calls.push(method);
      if (method === 'system.requestInputAccess') return Promise.resolve(result);
      if (method === RPC.automationRuns) return Promise.resolve({ runs: [] });
      if (method === RPC.automationLibrarySnapshot) {
        const definitions = { actions: [], events: [], plugins: [], actionTypes: [], translations: {} };
        return Promise.resolve({
          hostId: FIXTURE_ID.hostA,
          hostInstanceId: FIXTURE_ID.instanceA,
          revision: '0',
          definitionDigest: libraryDefinitionDigest(definitions, []),
          profileGenerations: { default: 1 },
          catalog: { packs: [], activeId: 'default', templates: [] },
          definitions,
          resourceVersions: [],
        });
      }
      return Promise.resolve({ actions: [], events: [], plugins: [], actionTypes: [], translations: {} });
    });
    return { client, calls };
  }

  test('granted access refreshes and clears the pending flag', async () => {
    const { client, calls } = stubbed({ granted: true, message: 'granted' });
    const automation = useAutomation(client);
    automation.handleRequestHotkeyAccess();
    expect(automation.hotkeyAccessPending.value).toBe(true);
    await flushPromises();
    expect(calls.filter((method) => method === 'system.requestInputAccess')).toHaveLength(1);
    expect(calls).toContain(RPC.automationLibrarySnapshot);
    expect(automation.hotkeyAccessPending.value).toBe(false);
    expect(automation.behaviorError.value).toBe('');
  });

  test('denied access surfaces the host message without refreshing', async () => {
    const { client, calls } = stubbed({ granted: false, message: 'dismissed' });
    const automation = useAutomation(client);
    automation.handleRequestHotkeyAccess();
    await flushPromises();
    expect(automation.hotkeyAccessPending.value).toBe(false);
    expect(automation.behaviorError.value).toBe('dismissed');
    expect(calls).not.toContain(RPC.automationSnapshot);
  });

  test('double clicks issue a single request', async () => {
    const { client, calls } = stubbed({ granted: true, message: 'granted' });
    const automation = useAutomation(client);
    automation.handleRequestHotkeyAccess();
    automation.handleRequestHotkeyAccess();
    await flushPromises();
    expect(calls.filter((method) => method === 'system.requestInputAccess')).toHaveLength(1);
  });
});

test('10k run completions commit one bounded recent-run patch', async () => {
  const { client, emitTopic } = createFakeControlClient(notStubbed);
  const automation = useAutomation(client);
  const before = automation.behaviorRuns.value;
  for (let i = 0; i < 10_000; i += 1) {
    emitTopic('automation.run.completed', { run: { id: `run-${i}`, at: i, status: 'ok', summary: 'done' } });
  }
  expect(automation.behaviorRuns.value).toBe(before);
  await new Promise((resolve) => setTimeout(resolve, 120));
  expect(automation.behaviorRuns.value).toHaveLength(60);
  expect(automation.behaviorRuns.value[0]?.id).toBe('run-9999');
  automation.setPresentationActive(false);
  const hidden = automation.behaviorRuns.value;
  emitTopic('automation.run.completed', { run: { id: 'hidden', at: 10_000 } });
  expect(automation.behaviorRuns.value).toBe(hidden);
  automation.dispose();
  expect(automation.diagnostics().timers).toBe(0);
});
