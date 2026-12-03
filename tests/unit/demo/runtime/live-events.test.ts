import { describe, expect, it } from 'vitest';
import { create, toBinary } from '@bufbuild/protobuf';
import { parseLiveBatch } from '../../../../src/web/demo/runtime/live-events.ts';
import { ProtoMessageFetchResultSchema } from '../../../../src/web/demo/vendor/tiktok-live/gen/webcast/shared/message_pb.js';
import { WebcastChatMessageSchema, WebcastLikeMessageSchema } from '../../../../src/web/demo/vendor/tiktok-live/gen/webcast/model/message/messages_pb.js';
import { UserSchema } from '../../../../src/web/demo/vendor/tiktok-live/gen/webcast/model/base/user_2_pb.js';

function batchPayload(): Uint8Array {
  const author = create(UserSchema, { id: 42n, nickname: 'Luna', displayId: 'luna', secUid: 'sec' });
  const chat = create(WebcastChatMessageSchema, { content: 'hola en vivo', user: author });
  const like = create(WebcastLikeMessageSchema, { count: 7, total: 30n, user: author });
  return toBinary(ProtoMessageFetchResultSchema, create(ProtoMessageFetchResultSchema, {
    internalExt: 'cursor-ext',
    needAck: true,
    heartbeatDuration: 5000n,
    messages: [
      { method: 'WebcastChatMessage', payload: toBinary(WebcastChatMessageSchema, chat), msgId: 99n, isHistory: false },
      { method: 'WebcastLikeMessage', payload: toBinary(WebcastLikeMessageSchema, like), msgId: 100n, isHistory: true },
    ],
  }));
}

describe('parseLiveBatch', () => {
  it('decodes envelope metadata and normalizes each message in wire order', () => {
    const batch = parseLiveBatch(batchPayload());
    expect(batch.internalExt).toBe('cursor-ext');
    expect(batch.needAck).toBe(true);
    expect(batch.heartbeatMs).toBe(5000);
    expect(batch.events).toHaveLength(2);
    const [chat, like] = batch.events;
    expect(chat).toMatchObject({
      type: 'chat', msgId: '99', isHistory: false,
      comment: 'hola en vivo',
      user: { uniqueId: 'luna', nickname: 'Luna', userId: '42', secUid: 'sec' },
    });
    expect(like).toMatchObject({
      type: 'like', msgId: '100', isHistory: true,
      count: 7, total: 30,
      user: { uniqueId: 'luna' },
    });
  });

  it('never throws on an unmodelled method or a corrupt payload', () => {
    const corrupt = toBinary(ProtoMessageFetchResultSchema, create(ProtoMessageFetchResultSchema, {
      messages: [
        { method: 'WebcastChatMessage', payload: new Uint8Array([0xff, 0xff]), msgId: 1n, isHistory: false },
        { method: 'WebcastUnseenMessage', payload: new Uint8Array(), msgId: 2n, isHistory: false },
      ],
    }));
    const batch = parseLiveBatch(corrupt);
    expect(batch.events.map((event) => event.type)).toEqual(['unknown', 'unknown']);
    expect(batch.events[0]?.method).toBe('WebcastChatMessage');
  });
});
