import { isPlainRecord } from '@/shared/api/control-wire.ts';
import { DemoRpcError } from './transport.ts';
import { ackFrame, decodeBatchHint, decodePushFrame, enterRoomFrame, heartbeatFrame } from './live-protobuf.ts';

export const LIVE_RELAY_API_URL = 'https://ttl-live-signer.nglmercer.workers.dev';
const OPEN_TIMEOUT_MS = 15_000;
const HEARTBEAT_MS = 10_000;

export interface LiveRelayStats {
  messages: number;
  bytes: number;
  acks: number;
  decodeErrors: number;
}

export interface LiveRelaySession {
  readonly roomId: string;
  stats(): LiveRelayStats;
  close(): void;
  setCloseHandler(handler: ((code: number, reason: string) => void) | null): void;
}

function apiError(payload: unknown, fallback: string): DemoRpcError {
  const error = isPlainRecord(payload) && isPlainRecord(payload['error']) ? payload['error'] : null;
  const code = typeof error?.['code'] === 'string' ? error['code'].toLowerCase() : 'live_connect_failed';
  const message = typeof error?.['message'] === 'string' ? error['message'] : fallback;
  return new DemoRpcError(code, message);
}

async function ticket(apiBase: string, uniqueId: string): Promise<{ roomId: string }> {
  let response: Response;
  try {
    response = await fetch(`${apiBase}/v1/connect`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ uniqueId }),
      signal: AbortSignal.timeout(OPEN_TIMEOUT_MS),
    });
  } catch {
    throw new DemoRpcError('network_unavailable', 'The public LIVE relay could not be reached.');
  }
  const payload: unknown = await response.json().catch(() => null);
  if (!response.ok) throw apiError(payload, `The LIVE relay returned HTTP ${response.status}.`);
  if (!isPlainRecord(payload) || payload['status'] !== 'live' || typeof payload['roomId'] !== 'string' || !/^\d+$/.test(payload['roomId'])) {
    throw new DemoRpcError('creator_offline', 'This creator is not live right now.');
  }
  return { roomId: payload['roomId'] };
}

function socketUrl(apiBase: string, uniqueId: string): string {
  const url = new URL('/v1/live', apiBase);
  url.searchParams.set('uniqueId', uniqueId);
  url.protocol = url.protocol === 'http:' ? 'ws:' : 'wss:';
  return url.toString();
}

function waitForOpen(socket: WebSocket): Promise<void> {
  return new Promise((resolve, reject) => {
    let settled = false;
    const cleanup = () => {
      clearTimeout(timer);
      socket.removeEventListener('open', opened);
      socket.removeEventListener('error', failed);
      socket.removeEventListener('close', closed);
    };
    const finish = (callback: () => void) => {
      if (settled) return;
      settled = true;
      cleanup();
      callback();
    };
    const opened = () => finish(() => resolve());
    const failed = () => finish(() => {
      try { socket.close(); } catch { /* already closed */ }
      reject(new DemoRpcError('network_unavailable', 'The LIVE relay WebSocket could not be opened.'));
    });
    const closed = () => finish(() => reject(new DemoRpcError('network_unavailable', 'The LIVE relay WebSocket closed before opening.')));
    const timer = setTimeout(() => failed(), OPEN_TIMEOUT_MS);
    socket.addEventListener('open', opened);
    socket.addEventListener('error', failed);
    socket.addEventListener('close', closed);
  });
}

function copyBytes(input: Uint8Array): Uint8Array<ArrayBuffer> {
  const copy = new Uint8Array(input.byteLength);
  copy.set(input);
  return copy;
}

async function gunzip(input: Uint8Array): Promise<Uint8Array<ArrayBuffer>> {
  const stream = new Blob([copyBytes(input)]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function messageBytes(data: unknown): Promise<Uint8Array<ArrayBuffer> | null> {
  if (data instanceof ArrayBuffer) return new Uint8Array(data);
  if (ArrayBuffer.isView(data)) return copyBytes(new Uint8Array(data.buffer, data.byteOffset, data.byteLength));
  if (data instanceof Blob) return new Uint8Array(await data.arrayBuffer());
  return null;
}

export async function openLiveRelay(uniqueId: string, apiBase = LIVE_RELAY_API_URL): Promise<LiveRelaySession> {
  const base = apiBase.replace(/\/+$/, '');
  const { roomId } = await ticket(base, uniqueId);
  const socket = new WebSocket(socketUrl(base, uniqueId));
  socket.binaryType = 'arraybuffer';
  await waitForOpen(socket);

  let closed = false;
  let closeHandler: ((code: number, reason: string) => void) | null = null;
  const stats: LiveRelayStats = { messages: 0, bytes: 0, acks: 0, decodeErrors: 0 };
  const heartbeat = setInterval(() => {
    if (closed || socket.readyState !== WebSocket.OPEN) return;
    try { socket.send(heartbeatFrame(roomId)); }
    catch { socket.close(1011, 'heartbeat failed'); }
  }, HEARTBEAT_MS);

  const finish = (code: number, reason: string) => {
    if (closed) return;
    closed = true;
    clearInterval(heartbeat);
    closeHandler?.(code, reason);
  };

  async function process(data: unknown): Promise<void> {
    const input = await messageBytes(data);
    if (!input) return;
    stats.messages += 1;
    stats.bytes += input.byteLength;
    try {
      const frame = decodePushFrame(input);
      if (frame.payloadType !== 'msg') return;
      const compressed = frame.headers.get('compress_type') === 'gzip';
      const batch = decodeBatchHint(compressed ? await gunzip(frame.payload) : frame.payload);
      if (batch.needAck && socket.readyState === WebSocket.OPEN) {
        socket.send(ackFrame(frame.logId, batch.internalExt));
        stats.acks += 1;
      }
    } catch {
      stats.decodeErrors += 1;
    }
  }

  socket.addEventListener('message', (event) => { void process(event.data); });
  socket.addEventListener('close', (event) => finish(event.code, event.reason));
  socket.addEventListener('error', () => { stats.decodeErrors += 1; });

  try {
    socket.send(enterRoomFrame(roomId));
  } catch {
    clearInterval(heartbeat);
    try { socket.close(); } catch { /* already closed */ }
    throw new DemoRpcError('network_unavailable', 'The LIVE relay could not join the room.');
  }

  return {
    roomId,
    stats: () => ({ ...stats }),
    close() {
      if (closed) return;
      try { socket.close(1000, 'demo disconnect'); } catch { finish(1000, 'demo disconnect'); }
    },
    setCloseHandler(handler) {
      closeHandler = handler;
    },
  };
}
