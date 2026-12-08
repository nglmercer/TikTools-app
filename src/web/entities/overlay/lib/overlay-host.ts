import { isPlainRecord as isRecord } from '@/shared/api/control-wire.ts';

export const GATEWAY_DEFAULT_HOST = '127.0.0.1';
export const GATEWAY_DEFAULT_PORT = 17452;

/** Starter kinds the editor can create local widget documents from. */
export const widgetKinds = ['follow', 'gift', 'chat', 'share', 'subscribe', 'likes', 'ranking', 'reveal'] as const;
export type WidgetKind = (typeof widgetKinds)[number];

export function isWidgetKind(value: unknown): value is WidgetKind {
  return typeof value === 'string' && (widgetKinds as readonly string[]).includes(value);
}

export type GatewayState =
  | 'missing'
  | 'disabled'
  | 'stopped'
  | 'starting'
  | 'credential-unavailable'
  | 'assets-missing'
  | 'unreachable'
  | 'ready';

export interface GatewayStatus {
  state: GatewayState;
  port: number;
  error: string | null;
}

const gatewayStates: readonly GatewayState[] = [
  'missing',
  'disabled',
  'stopped',
  'starting',
  'credential-unavailable',
  'assets-missing',
  'unreachable',
  'ready',
];

export type GatewayTone = 'ok' | 'busy' | 'error' | 'off';

export function gatewayTone(state: GatewayState | null): GatewayTone {
  if (state === 'ready') return 'ok';
  if (state === 'starting' || state === null) return 'busy';
  if (state === 'missing' || state === 'disabled' || state === 'stopped') return 'off';
  return 'error';
}

export function parseGatewayStatus(value: unknown): GatewayStatus {
  if (!isRecord(value)) return { state: 'unreachable', port: GATEWAY_DEFAULT_PORT, error: null };
  const rawState = value['state'];
  const rawPort = value['port'];
  const rawError = value['error'];
  const state = gatewayStates.includes(rawState as GatewayState) ? (rawState as GatewayState) : 'unreachable';
  const port =
    typeof rawPort === 'number' && Number.isInteger(rawPort) && rawPort >= 1 && rawPort <= 65535 ? rawPort : GATEWAY_DEFAULT_PORT;
  const error = typeof rawError === 'string' && rawError.trim() !== '' ? rawError : null;
  return { state, port, error };
}
