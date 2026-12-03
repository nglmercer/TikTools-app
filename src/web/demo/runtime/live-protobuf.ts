const MAX_FRAME_BYTES = 16 * 1024 * 1024;
const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();

function concat(parts: Uint8Array[]): Uint8Array<ArrayBuffer> {
  const output = new Uint8Array(parts.reduce((total, part) => total + part.byteLength, 0));
  let offset = 0;
  for (const part of parts) {
    output.set(part, offset);
    offset += part.byteLength;
  }
  return output;
}

function varint(value: bigint | number): Uint8Array<ArrayBuffer> {
  let current = BigInt(value);
  if (current < 0n) throw new RangeError('protobuf varint must be non-negative');
  const output: number[] = [];
  do {
    const byte = Number(current & 0x7fn);
    current >>= 7n;
    output.push(current ? byte | 0x80 : byte);
  } while (current);
  return new Uint8Array(output);
}

function key(field: number, wire: number): Uint8Array<ArrayBuffer> {
  return varint((field << 3) | wire);
}

function int64Field(field: number, value: bigint | number): Uint8Array<ArrayBuffer> {
  return concat([key(field, 0), varint(value)]);
}

function bytesField(field: number, value: Uint8Array): Uint8Array<ArrayBuffer> {
  return concat([key(field, 2), varint(value.byteLength), value]);
}

function stringField(field: number, value: string): Uint8Array<ArrayBuffer> {
  return bytesField(field, textEncoder.encode(value));
}

function pushFrame(payloadType: string, payload: Uint8Array, logId = 0n): Uint8Array<ArrayBuffer> {
  return concat([
    ...(logId > 0n ? [int64Field(2, logId)] : []),
    stringField(6, 'pb'),
    stringField(7, payloadType),
    ...(payload.byteLength ? [bytesField(8, payload)] : []),
  ]);
}

function nonNegativeInt64(value: string): bigint {
  const integer = BigInt(value);
  if (integer < 0n) throw new RangeError('protobuf int64 values must be non-negative');
  return integer;
}

export function enterRoomFrame(roomId: string): Uint8Array<ArrayBuffer> {
  const payload = concat([
    int64Field(1, nonNegativeInt64(roomId)),
    int64Field(4, 12n),
    stringField(5, 'audience'),
    stringField(9, '0'),
  ]);
  return pushFrame('im_enter_room', payload);
}

export function heartbeatFrame(roomId: string): Uint8Array<ArrayBuffer> {
  return pushFrame('hb', concat([int64Field(1, nonNegativeInt64(roomId))]));
}

export function ackFrame(logId: bigint, internalExt: string): Uint8Array<ArrayBuffer> {
  return pushFrame('ack', textEncoder.encode(internalExt), logId);
}

class Reader {
  position = 0;
  constructor(readonly input: Uint8Array) {}

  get done(): boolean {
    return this.position >= this.input.byteLength;
  }

  varint(): bigint {
    let value = 0n;
    let shift = 0n;
    for (let index = 0; index < 10; index += 1) {
      const byte = this.input[this.position++];
      if (byte === undefined) throw new Error('truncated protobuf varint');
      if (index === 9 && byte > 1) throw new Error('overflowing protobuf varint');
      value |= BigInt(byte & 0x7f) << shift;
      if (!(byte & 0x80)) return value;
      shift += 7n;
    }
    throw new Error('overflowing protobuf varint');
  }

  take(length: number): Uint8Array {
    if (!Number.isSafeInteger(length) || length < 0 || length > this.input.byteLength - this.position) {
      throw new Error('truncated protobuf field');
    }
    const output = this.input.subarray(this.position, this.position + length);
    this.position += length;
    return output;
  }

  value(wire: number): bigint | Uint8Array {
    if (wire === 0) return this.varint();
    if (wire === 1) return this.take(8);
    if (wire === 2) {
      const length = this.varint();
      if (length > BigInt(this.input.byteLength - this.position)) throw new Error('truncated protobuf field');
      return this.take(Number(length));
    }
    if (wire === 5) return this.take(4);
    throw new Error('unsupported protobuf wire type');
  }
}

function text(value: Uint8Array): string {
  return textDecoder.decode(value);
}

function headerFields(input: Uint8Array): [string, string] {
  const reader = new Reader(input);
  let keyText = '';
  let valueText = '';
  while (!reader.done) {
    const tag = reader.varint();
    const field = Number(tag >> 3n);
    const wire = Number(tag & 7n);
    const value = reader.value(wire);
    if (field === 1 && value instanceof Uint8Array) keyText = text(value);
    if (field === 2 && value instanceof Uint8Array) valueText = text(value);
  }
  return [keyText, valueText];
}

export interface PushFrameView {
  logId: bigint;
  payloadType: string;
  payload: Uint8Array;
  headers: Map<string, string>;
}

export function decodePushFrame(input: Uint8Array): PushFrameView {
  if (input.byteLength > MAX_FRAME_BYTES) throw new Error('frame exceeds byte limit');
  const reader = new Reader(input);
  let logId = 0n;
  let payloadType = '';
  let payload: Uint8Array = new Uint8Array();
  const headers = new Map<string, string>();
  while (!reader.done) {
    const tag = reader.varint();
    if (tag === 0n || tag > 0xffffffffn) throw new Error('invalid protobuf field tag');
    const field = Number(tag >> 3n);
    const wire = Number(tag & 7n);
    const value = reader.value(wire);
    if (field === 2 && typeof value === 'bigint') logId = value;
    else if (field === 5 && value instanceof Uint8Array) {
      const [name, headerValue] = headerFields(value);
      headers.set(name, headerValue);
    } else if (field === 7 && value instanceof Uint8Array) payloadType = text(value);
    else if (field === 8 && value instanceof Uint8Array) payload = value;
  }
  return { logId, payloadType, payload, headers };
}

export interface BatchHint {
  internalExt: string;
  needAck: boolean;
}

export function decodeBatchHint(input: Uint8Array): BatchHint {
  if (input.byteLength > MAX_FRAME_BYTES) throw new Error('batch exceeds byte limit');
  const reader = new Reader(input);
  let internalExt = '';
  let needAck = false;
  while (!reader.done) {
    const tag = reader.varint();
    if (tag === 0n || tag > 0xffffffffn) throw new Error('invalid protobuf field tag');
    const field = Number(tag >> 3n);
    const wire = Number(tag & 7n);
    const value = reader.value(wire);
    if (field === 5 && value instanceof Uint8Array) internalExt = text(value);
    else if (field === 9 && typeof value === 'bigint') needAck = value !== 0n;
  }
  return { internalExt, needAck };
}
