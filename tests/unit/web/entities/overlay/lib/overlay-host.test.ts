import { describe, expect, it } from 'vitest';
import {
  GATEWAY_DEFAULT_PORT,
  gatewayTone,
  isWidgetKind,
  parseGatewayStatus,
} from '../../../../../../src/web/entities/overlay/lib/overlay-host.ts';

describe('overlay host', () => {
  it('passes valid gateway payloads through', () => {
    expect(parseGatewayStatus({ state: 'ready', port: 19999, error: null })).toEqual({ state: 'ready', port: 19999, error: null });
    expect(parseGatewayStatus({ state: 'starting', port: 17452, error: 'retry' })).toEqual({
      state: 'starting',
      port: 17452,
      error: 'retry',
    });
  });

  it('coerces garbage into an unreachable status with safe defaults', () => {
    const fallback = { state: 'unreachable', port: GATEWAY_DEFAULT_PORT, error: null };
    expect(parseGatewayStatus(null)).toEqual(fallback);
    expect(parseGatewayStatus({ state: 'melted', port: 0, error: '  ' })).toEqual(fallback);
    expect(parseGatewayStatus({ state: 'ready', port: 99999 })).toEqual({ ...fallback, state: 'ready' });
  });

  it('maps gateway states to a display tone', () => {
    expect(gatewayTone('ready')).toBe('ok');
    expect(gatewayTone('starting')).toBe('busy');
    expect(gatewayTone(null)).toBe('busy');
    expect(gatewayTone('disabled')).toBe('off');
    expect(gatewayTone('unreachable')).toBe('error');
  });

  it('recognises widget starter kinds', () => {
    expect(isWidgetKind('gift')).toBe(true);
    expect(isWidgetKind('reveal')).toBe(true);
    expect(isWidgetKind('banner')).toBe(false);
    expect(isWidgetKind(42)).toBe(false);
  });
});
