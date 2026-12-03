import { isPlainRecord } from '@/shared/api/control-wire.ts';
import { DemoRpcError } from './transport.ts';
import { ackFrame, decodeBatchHint, decodePushFrame, enterRoomFrame, heartbeatFrame } from './live-protobuf.ts';
// Type-only: erased at compile time, so the vendored decoder never reaches the
// deterministic demo bundle. The runtime decode arrives through the lazy
// dynamic import of ./live-events.ts below.
import type { LiveEvent } from '../vendor/tiktok-live/types.ts';

export const LIVE_RELAY_API_URL = 'https://ttl-live-signer.nglmercer.workers.dev';
const OPEN_TIMEOUT_MS = 15_000;
const HEARTBEAT_MS = 10_000;

export interface LiveRelayStats {
  messages: number;
  bytes: number;
  acks: number;
  decodeErrors: number;
}

export interface LiveRelaySnapshot {
  viewers: number;
  totalUsers: number;
  gifts: Array<{ id: string; name: string; diamondCount: number; iconUrl?: string }>;
}

export interface LiveRelaySession {
  readonly roomId: string;
  readonly snapshot: LiveRelaySnapshot | null;
  stats(): LiveRelayStats;
  close(): void;
  setCloseHandler(handler: ((code: number, reason: string) => void) | null): void;
}

export interface LiveRelayHandlers {
  /** Decoded room events in wire order; roomUser carries viewer statistics. */
  onEvents?: (events: LiveEvent[]) => void;
}

type LiveEventsModule = typeof import('./live-events.ts');

function apiError(payload: unknown, fallback: string): DemoRpcError {
  const error = isPlainRecord(payload) && isPlainRecord(payload['error']) ? payload['error'] : null;
  const code = typeof error?.['code'] === 'string' ? error['code'].toLowerCase() : 'live_connect_failed';
  const message = typeof error?.['message'] === 'string' ? error['message'] : fallback;
  return new DemoRpcError(code, message);
}

async function ticket(apiBase: string, uniqueId: string): Promise<{ roomId: string; relayToken: string }> {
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
  // Since the relay-token hardening the ticket is what authorizes the socket:
  // browser WebSockets cannot send an Authorization header, so the short-lived
  // token travels in the relay URL instead.
  if (typeof payload['relayToken'] !== 'string' || !payload['relayToken']) {
    throw new DemoRpcError('live_connect_failed', 'The LIVE relay ticket did not carry a relay token.');
  }
  return { roomId: payload['roomId'], relayToken: payload['relayToken'] };
}

function finiteNumber(value: unknown): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : 0;
}

function parseSnapshot(payload: unknown): LiveRelaySnapshot | null {
  if (!isPlainRecord(payload) || payload['status'] !== 'live' || !isPlainRecord(payload['roomInfo'])) return null;
  const roomInfo = payload['roomInfo'];
  const gifts: LiveRelaySnapshot['gifts'] = [];
  if (Array.isArray(payload['gifts'])) {
    for (const item of payload['gifts']) {
      if (!isPlainRecord(item)) continue;
      const id = finiteNumber(item['id']);
      const name = typeof item['name'] === 'string' ? item['name'] : '';
      if (!Number.isSafeInteger(id) || id <= 0 || !name) continue;
      gifts.push({
        id: String(id),
        name,
        diamondCount: finiteNumber(item['diamondCount']),
        ...(typeof item['iconUrl'] === 'string' && item['iconUrl'] ? { iconUrl: item['iconUrl'] } : {}),
      });
    }
  }
  return {
    viewers: finiteNumber(roomInfo['viewerCount']),
    totalUsers: finiteNumber(roomInfo['totalViewers']),
    gifts,
  };
}

async function snapshot(apiBase: string, uniqueId: string): Promise<LiveRelaySnapshot | null> {
  try {
    const response = await fetch(`${apiBase}/v1/snapshot`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ uniqueId }),
      signal: AbortSignal.timeout(OPEN_TIMEOUT_MS),
    });
    if (!response.ok) return null;
    return parseSnapshot(await response.json().catch(() => null));
  } catch {
    return null;
  }
}

function socketUrl(apiBase: string, uniqueId: string, relayToken: string): string {
  const url = new URL('/v1/live', apiBase);
  url.searchParams.set('uniqueId', uniqueId);
  url.searchParams.set('relayToken', relayToken);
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

export async function openLiveRelay(uniqueId: string, apiBase = LIVE_RELAY_API_URL, handlers: LiveRelayHandlers = {}): Promise<LiveRelaySession> {
  const base = apiBase.replace(/\/+$/, '');
  const snapshotPromise = snapshot(base, uniqueId);
  const { roomId, relayToken } = await ticket(base, uniqueId);
  const socket = new WebSocket(socketUrl(base, uniqueId, relayToken));
  socket.binaryType = 'arraybuffer';
  await waitForOpen(socket);
  const initialSnapshot = await snapshotPromise;
  if (socket.readyState !== WebSocket.OPEN) {
    try { socket.close(); } catch { /* already closed */ }
    throw new DemoRpcError('network_unavailable', 'The LIVE relay WebSocket closed before joining the room.');
  }

  let closed = false;
  let closeHandler: ((code: number, reason: string) => void) | null = null;
  const stats: LiveRelayStats = { messages: 0, bytes: 0, acks: 0, decodeErrors: 0 };

  // TikTok directs the heartbeat cadence per room inside the fetch batch; the
  // fixed interval is only the initial fallback until the first batch arrives.
  let heartbeatMs = HEARTBEAT_MS;
  let heartbeatTimer: ReturnType<typeof setTimeout> | null = null;
  const scheduleHeartbeat = (): void => {
    heartbeatTimer = setTimeout(() => {
      if (!closed && socket.readyState === WebSocket.OPEN) {
        try { socket.send(heartbeatFrame(roomId)); }
        catch { socket.close(1011, 'heartbeat failed'); }
      }
      if (!closed) scheduleHeartbeat();
    }, heartbeatMs);
  };
  scheduleHeartbeat();
  const stopHeartbeat = (): void => {
    if (heartbeatTimer !== null) clearTimeout(heartbeatTimer);
    heartbeatTimer = null;
  };

  // The schema decoder is a separate lazy chunk: it starts downloading after
  // the socket is open and only real-live mode ever pays for it. When it cannot
  // load, the minimal hint parser still keeps ACKs — and the room — alive.
  let parserModule: LiveEventsModule | null | undefined;
  async function loadParser(): Promise<LiveEventsModule | null> {
    if (parserModule !== undefined) return parserModule;
    try { parserModule = await import('./live-events.ts'); }
    catch { parserModule = null; }
    return parserModule;
  }

  const finish = (code: number, reason: string) => {
    if (closed) return;
    closed = true;
    stopHeartbeat();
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
      const batchPayload = compressed ? await gunzip(frame.payload) : frame.payload;
      let internalExt = '';
      let needAck = false;
      const parser = await loadParser();
      if (parser) {
        const batch = parser.parseLiveBatch(batchPayload);
        internalExt = batch.internalExt;
        needAck = batch.needAck;
        if (batch.heartbeatMs > 0) heartbeatMs = batch.heartbeatMs;
        if (batch.events.length > 0) handlers.onEvents?.(batch.events);
      } else {
        const batch = decodeBatchHint(batchPayload);
        internalExt = batch.internalExt;
        needAck = batch.needAck;
      }
      if (needAck && socket.readyState === WebSocket.OPEN) {
        socket.send(ackFrame(frame.logId, internalExt || '-'));
        stats.acks += 1;
      }
    } catch {
      stats.decodeErrors += 1;
    }
  }

  // Frames are processed one at a time in arrival order: event order is the
  // feed order, and a slow gunzip never interleaves two batches.
  let chain: Promise<void> = Promise.resolve();
  socket.addEventListener('message', (event) => {
    chain = chain.then(() => process(event.data)).catch(() => { stats.decodeErrors += 1; });
  });
  socket.addEventListener('close', (event) => finish(event.code, event.reason));
  socket.addEventListener('error', () => { stats.decodeErrors += 1; });

  try {
    socket.send(enterRoomFrame(roomId));
  } catch {
    stopHeartbeat();
    try { socket.close(); } catch { /* already closed */ }
    throw new DemoRpcError('network_unavailable', 'The LIVE relay could not join the room.');
  }

  return {
    roomId,
    snapshot: initialSnapshot,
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
