/** Wire contract shared by the host frontend and plugin webview frames. */

import type { JsonObject } from '../../../../../shared/json.ts';

export const BROKER_API_VERSION = 1;

export type BrokerMethod =
  | 'settings.get'
  | 'settings.set'
  | 'actions.execute'
  | 'options.get'
  | 'events.subscribe'
  | 'events.unsubscribe'
  | 'media.pick'
  | 'host.locale'
  | 'host.theme'
  | 'guides.announce';

export const BROKER_METHODS: readonly string[] = [
  'settings.get',
  'settings.set',
  'actions.execute',
  'options.get',
  'events.subscribe',
  'events.unsubscribe',
  'media.pick',
  'host.locale',
  'host.theme',
  'guides.announce',
];

/** Host-emitted topics a plugin may subscribe to: locale/theme changes.
 * Unlike plugin.* topics these never hit the control channel — the shim
 * synthesizes them locally from the host frontend state. */
export const HOST_EVENT_TOPICS = ['host.locale', 'host.theme', 'host.tour-start'] as const;

export function isHostEventTopic(topic: string): boolean {
  return (HOST_EVENT_TOPICS as readonly string[]).includes(topic);
}

export interface BrokerRequest {
  apiVersion: number;
  id: string;
  method: BrokerMethod;
  params: Record<string, unknown>;
}

export interface BrokerOkResponse {
  apiVersion: number;
  id: string;
  ok: true;
  result: unknown;
}

export interface BrokerErrorResponse {
  apiVersion: number;
  id: string;
  ok: false;
  error: string;
}

export type BrokerResponse = BrokerOkResponse | BrokerErrorResponse;

export interface BrokerEvent {
  apiVersion: number;
  event: string;
  data: unknown;
}

export interface MediaPickOptions {
  mode?: string;
  kind?: string;
  title?: string;
  initialDirectory?: string;
  extensions?: string[];
}

export interface BrokerBackend {
  getSettings(signal?: AbortSignal): Promise<Record<string, unknown>>;
  pickMedia(options: MediaPickOptions, signal?: AbortSignal): Promise<unknown>;
  setSettings(values: Record<string, unknown>, signal?: AbortSignal): Promise<Record<string, unknown>>;
  executeAction(action: string, config: Record<string, unknown>, signal?: AbortSignal): Promise<unknown>;
  getOptions(source: string, refresh: boolean, context?: JsonObject, signal?: AbortSignal): Promise<{ options: unknown[]; selected: string | null }>;
  getLocale(): Promise<string>;
  getTheme(): Promise<string>;
}
