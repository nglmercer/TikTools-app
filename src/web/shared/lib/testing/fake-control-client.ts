import { createPinia, setActivePinia } from 'pinia';
import { createApp, type Plugin } from 'vue';
import type { ControlCallOptions, ControlClient, GapHandler, PushHandler, RpcParams, TopicHandler } from '@/shared/api/control-client.ts';
import { controlClientKey } from '@/shared/api/use-control-client.ts';

export interface RecordedCall {
  method: string;
  params: RpcParams | undefined;
}

/** Adds a listener to the set kept under `key` and returns the function that removes it. */
function subscribe<T>(registry: Map<string, Set<T>>, key: string, listener: T): () => void {
  const listeners = registry.get(key) ?? new Set<T>();
  listeners.add(listener);
  registry.set(key, listeners);
  return () => void listeners.delete(listener);
}

/**
 * A control client that answers calls through `handler` and records them.
 *
 * Besides the recorded `calls`, it keeps the topic, push and gap listeners a store registers so a test can
 * deliver them (`emitTopic`, `emitPush`, `emitGap`) and check that a store released them (`listenerCount`).
 */
export function createFakeControlClient(handler: (method: string, params: RpcParams | undefined, options?: ControlCallOptions) => unknown) {
  const calls: RecordedCall[] = [];
  const topics = new Map<string, Set<TopicHandler<never>>>();
  const pushes = new Map<string, Set<PushHandler>>();
  const gaps = new Set<GapHandler>();
  const untyped: Function = handler;
  const client: ControlClient = {
    attach: () => {},
    detach: () => {},
    call: async <T = unknown>(method: string, params?: RpcParams, options?: ControlCallOptions): Promise<T> => {
      calls.push({ method, params });
      // The untyped Reflect.apply overload returns any, so the handler's result flows into the caller's chosen T.
      return Reflect.apply(untyped, undefined, [method, params, options]);
    },
    onTopic: (topic, listener) => subscribe(topics, topic, listener),
    onPush: (type, listener) => subscribe(pushes, type, listener),
    onTransportError: () => () => {},
    onGap: (listener) => {
      gaps.add(listener);
      return () => void gaps.delete(listener);
    },
  };
  return {
    client,
    calls,
    /** Delivers `data` to every listener registered for `topic`. */
    emitTopic(topic: string, data: unknown): void {
      for (const listener of topics.get(topic) ?? []) Reflect.apply(listener, undefined, [data]);
    },
    /** Delivers a legacy host push of the given type to its listeners. */
    emitPush(type: string, message: unknown): void {
      for (const listener of pushes.get(type) ?? []) Reflect.apply(listener, undefined, [message]);
    },
    /** Reports that `lost` events were dropped from the stream. */
    emitGap(lost = 0): void {
      for (const listener of gaps) listener(lost);
    },
    /** Number of topic and push listeners still registered. */
    listenerCount(): number {
      return [...topics.values(), ...pushes.values()].reduce((total, listeners) => total + listeners.size, 0);
    },
  };
}

export function storePlugins(client: ControlClient): Plugin[] {
  return [createPinia(), { install: (app) => void app.provide(controlClientKey, client) }];
}

export function createStoreHarness(client: ControlClient) {
  const pinia = createPinia();
  const host = createApp({ render: () => null });
  host.use(pinia).provide(controlClientKey, client);
  setActivePinia(pinia);
  const plugins: Plugin[] = [pinia, { install: (app) => void app.provide(controlClientKey, client) }];
  return { plugins, use: <T>(factory: () => T): T => host.runWithContext(factory) };
}
