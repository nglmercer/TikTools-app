/**
 * Lazy-loaded LIVE batch decoder: the vendored protobuf schemas and event
 * normaliser (~100 KiB gzip) only reach the browser when a real `?live=1`
 * connection is established, so the deterministic demo never pays for them.
 */
import { fromBinary } from '@bufbuild/protobuf';
import { ProtoMessageFetchResultSchema } from '../vendor/tiktok-live/gen/webcast/shared/message_pb.js';
import { decodeEvent } from '../vendor/tiktok-live/events.ts';
import type { LiveEvent } from '../vendor/tiktok-live/types.ts';

export interface LiveBatch {
  internalExt: string;
  needAck: boolean;
  heartbeatMs: number;
  events: LiveEvent[];
}

export function parseLiveBatch(payload: Uint8Array): LiveBatch {
  const batch = fromBinary(ProtoMessageFetchResultSchema, payload, { readUnknownFields: false });
  const events: LiveEvent[] = [];
  for (const item of batch.messages) {
    events.push({
      ...decodeEvent(item.method, item.payload),
      msgId: item.msgId.toString(),
      isHistory: item.isHistory,
    });
  }
  const heartbeatMs = Number(batch.heartbeatDuration);
  return {
    internalExt: batch.internalExt,
    needAck: batch.needAck,
    heartbeatMs: Number.isFinite(heartbeatMs) ? heartbeatMs : 0,
    events,
  };
}
