import { describe, expect, it } from 'vitest';
import { ackFrame, decodeBatchHint, decodePushFrame, enterRoomFrame, heartbeatFrame } from '../../../../src/web/demo/runtime/live-protobuf.ts';

function hex(value: Uint8Array): string {
  return [...value].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

describe('demo live protobuf transport frames', () => {
  it('encodes enter-room and heartbeat frames byte-for-byte', () => {
    expect(hex(enterRoomFrame('1234567890123456789'))).toBe(
      '320270623a0d696d5f656e7465725f726f6f6d4219089582a6efc79e849111200c2a0861756469656e63654a0130',
    );
    expect(hex(heartbeatFrame('1234567890123456789'))).toBe(
      '320270623a026862420a089582a6efc79e849111',
    );
  });

  it('decodes frame and batch fields needed for acknowledgements', () => {
    const frame = decodePushFrame(enterRoomFrame('1234567890123456789'));
    expect(frame.payloadType).toBe('im_enter_room');
    expect(frame.logId).toBe(0n);
    expect(decodeBatchHint(new Uint8Array([0x2a, 0x03, 0x65, 0x78, 0x74, 0x48, 0x01]))).toEqual({
      internalExt: 'ext',
      needAck: true,
    });
    expect(hex(ackFrame(42n, 'ext'))).toBe('102a320270623a0361636b4203657874');
  });
});
