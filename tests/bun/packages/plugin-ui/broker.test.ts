import { afterEach, expect, test } from 'bun:test';

import { createBrokerClient, PluginBroker } from '../../../../packages/plugin-ui/src/broker.ts';

type BrokerMessageEvent = {
  data: unknown;
  origin?: string;
  source?: unknown;
};

type BrokerMessageListener = (event: BrokerMessageEvent) => void;

type FakeWindow = {
  parent: unknown;
  tiktools?: unknown;
  location?: { href: string };
  addEventListener: (type: string, listener: BrokerMessageListener) => void;
  removeEventListener: (type: string, listener: (event: { data: unknown }) => void) => void;
  postToParent?: (message: unknown) => void;
};

const realWindow: unknown = Reflect.get(globalThis, 'window');

afterEach(() => {
  Reflect.set(globalThis, 'window', realWindow);
});

function installWindow(fake: FakeWindow): void {
  Reflect.set(globalThis, 'window', fake);
}

function listenersOf(fake: FakeWindow): BrokerMessageListener[] {
  const collected: BrokerMessageListener[] = [];
  fake.addEventListener = (_type, listener) => {
    collected.push(listener);
  };
  return collected;
}

function nativeTikTools() {
  return {
    settings: {
      get: async () => ({ voice: 'M1' }),
      set: async (values: Record<string, unknown>) => values,
    },
    actions: {
      execute: async (action: string) => ({
        actionType: action,
        ok: true,
        summary: 'spoken',
        logs: new Array<string>(),
        durationMs: 1,
        error: null,
      }),
    },
    options: {
      get: async () => ({ options: [], selected: null }),
    },
    events: {
      subscribe: () => () => undefined,
    },
    host: {
      locale: async () => 'en',
      theme: async () => 'dark',
    },
  };
}

test('native injection wins over every other transport', async () => {
  const posted: unknown[] = [];
  const parent = { postMessage: (message: unknown) => posted.push(message) };
  const fake: FakeWindow = {
    parent,
    tiktools: nativeTikTools(),
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  };
  installWindow(fake);

  const broker = new PluginBroker();
  expect(broker.transport()).toBe('native');
  expect(broker.usesNativeTransport()).toBe(true);
  expect(await broker.getSettings()).toEqual({ voice: 'M1' });
  expect(await broker.getLocale()).toBe('en');
  const outcome = await broker.executeAction('acme.demo.speak', { text: 'hi' });
  expect(outcome.ok).toBe(true);
  expect(posted).toHaveLength(0);
  broker.dispose();
});

test('embedded frame without native injection uses postMessage', async () => {
  const posted: Array<Record<string, unknown>> = [];
  const parent = { postMessage: (message: Record<string, unknown>) => posted.push(message) };
  const fake: FakeWindow = {
    parent,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  };
  const listeners = listenersOf(fake);
  installWindow(fake);

  const broker = new PluginBroker();
  expect(broker.transport()).toBe('iframe');
  expect(broker.usesNativeTransport()).toBe(false);

  const pending = broker.getSettings();
  expect(posted).toHaveLength(1);
  expect(posted[0]).toMatchObject({ apiVersion: 1, method: 'settings.get' });
  const id = posted[0]?.id;
  if (typeof id !== 'string') throw new Error('broker request has no string id');
  expect(listeners).toHaveLength(1);
  listeners[0]?.({ data: { apiVersion: 1, id, ok: true, result: { voice: 'F2' } }, origin: 'null', source: parent });
  expect(await pending).toEqual({ voice: 'F2' });
  broker.dispose();
});


test('iframe broker ignores messages from another origin or source', async () => {
  const posted: Array<Record<string, unknown>> = [];
  const parent = { postMessage: (message: Record<string, unknown>) => posted.push(message) };
  const fake: FakeWindow = {
    parent,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  };
  const listeners = listenersOf(fake);
  installWindow(fake);

  const broker = new PluginBroker();
  const pending = broker.getSettings();
  const id = posted[0]?.id;
  if (typeof id !== 'string') throw new Error('broker request has no string id');
  listeners[0]?.({ data: { apiVersion: 1, id, ok: true, result: {} }, origin: 'https://evil.example', source: parent });
  listeners[0]?.({ data: { apiVersion: 1, id, ok: true, result: {} }, origin: 'null', source: {} });
  const timeout = new Promise((resolve) => setTimeout(() => resolve('still-pending'), 20));
  expect(await Promise.race([pending, timeout])).toBe('still-pending');
  listeners[0]?.({ data: { apiVersion: 1, id, ok: true, result: { voice: 'F3' } }, origin: 'null', source: parent });
  expect(await pending).toEqual({ voice: 'F3' });
  broker.dispose();
});

test('iframe broker accepts a loopback desktop dev host response', async () => {
  const posted: Array<Record<string, unknown>> = [];
  const parent = { postMessage: (message: Record<string, unknown>) => posted.push(message) };
  const fake: FakeWindow = {
    parent,
    location: { href: 'tiktools-plugin://app/tts/index.html' },
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  };
  const listeners = listenersOf(fake);
  installWindow(fake);

  const broker = new PluginBroker();
  const pending = broker.getSettings();
  const id = posted[0]?.id;
  if (typeof id !== 'string') throw new Error('broker request has no string id');
  listeners[0]?.({
    data: { apiVersion: 1, id, ok: true, result: { voice: 'M1' } },
    origin: 'http://127.0.0.1:39083',
    source: parent,
  });
  expect(await pending).toEqual({ voice: 'M1' });
  broker.dispose();
});

test('iframe broker accepts packaged shell host responses', async () => {
  for (const origin of ['tiktools://app', 'http://tiktools.app', 'http://tiktools.localhost']) {
    const posted: Array<Record<string, unknown>> = [];
    const parent = { postMessage: (message: Record<string, unknown>) => posted.push(message) };
    const fake: FakeWindow = {
      parent,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    };
    const listeners = listenersOf(fake);
    installWindow(fake);

    const broker = new PluginBroker();
    const pending = broker.getSettings();
    const id = posted[0]?.id;
    if (typeof id !== 'string') throw new Error('broker request has no string id');
    listeners[0]?.({
      data: { apiVersion: 1, id, ok: true, result: { voice: origin } },
      origin,
      source: parent,
    });
    expect(await pending).toEqual({ voice: origin });
    broker.dispose();
  }
});

test('top-level page with no native host fails explicitly and never self-posts', async () => {
  let posts = 0;
  const fake: FakeWindow & { postMessage: () => void } = {
    parent: undefined,
    tiktools: undefined,
    addEventListener: () => {
      throw new Error('must not listen when no host can answer');
    },
    removeEventListener: () => undefined,
    postMessage: () => {
      posts += 1;
    },
  };
  fake.parent = fake;
  installWindow(fake);

  const broker = new PluginBroker();
  expect(broker.transport()).toBe('unavailable');
  expect(broker.usesNativeTransport()).toBe(false);
  await expect(broker.getSettings()).rejects.toThrow('native plugin broker is unavailable');
  await expect(broker.getOptions('acme.demo.speak:voice')).rejects.toThrow(
    'native plugin broker is unavailable',
  );
  const unsubscribe = broker.subscribe('plugin.event', () => undefined);
  unsubscribe();
  expect(posts).toBe(0);
  broker.dispose();
});

test('partial native injection is rejected and stays explicit at top level', async () => {
  const fake: FakeWindow = {
    parent: undefined,
    tiktools: { settings: {}, actions: {}, options: {} },
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  };
  fake.parent = fake;
  installWindow(fake);

  const broker = new PluginBroker();
  expect(broker.transport()).toBe('unavailable');
  await expect(broker.getTheme()).rejects.toThrow('native plugin broker is unavailable');
  broker.dispose();
});

test('createBrokerClient builds a broker for the current window', () => {
  installWindow({ parent: undefined, tiktools: nativeTikTools(), addEventListener: () => undefined, removeEventListener: () => undefined });
  const broker = createBrokerClient();
  expect(broker).toBeInstanceOf(PluginBroker);
  expect(broker.transport()).toBe('native');
  broker.dispose();
});
