import { isPlainRecord } from '@/shared/api/control-wire.ts';
import type { LiveChannel } from '@/types.ts';
import { DemoRpcError } from './transport.ts';

const OPEN_TIMEOUT_MS = 15_000;

export interface LiveDiscoveryPage {
  rooms: LiveChannel[];
  nextCursor: string | null;
}

/**
 * Read-only browse of currently-live rooms through the public relay worker.
 * The worker proxies TikTok's unsigned live search; pagination is a server
 * continuation (`nextCursor`) because plain repeated offsets are answered
 * with empty pages.
 */
export async function fetchLiveDiscoveryPage(
  apiBase: string,
  keyword: string,
  cursor: string | null,
): Promise<LiveDiscoveryPage> {
  const url = new URL('/v1/discovery/channels', apiBase);
  if (keyword) url.searchParams.set('keyword', keyword);
  if (cursor) url.searchParams.set('cursor', cursor);
  let response: Response;
  try {
    response = await fetch(url.toString(), { signal: AbortSignal.timeout(OPEN_TIMEOUT_MS) });
  } catch {
    throw new DemoRpcError('network_unavailable', 'The public LIVE relay could not be reached.');
  }
  const payload: unknown = await response.json().catch(() => null);
  if (!response.ok) {
    const error = isPlainRecord(payload) && isPlainRecord(payload['error']) ? payload['error'] : null;
    // Worker codes lowercase to the discovery panel vocabulary: RATE_LIMITED
    // becomes the `rate_limited` status the store already knows how to show.
    const code = typeof error?.['code'] === 'string' ? error['code'].toLowerCase() : 'live_discovery_failed';
    const message = typeof error?.['message'] === 'string' ? error['message'] : `The LIVE discovery returned HTTP ${response.status}.`;
    throw new DemoRpcError(code, message);
  }
  if (!isPlainRecord(payload) || !Array.isArray(payload['rooms'])) {
    throw new DemoRpcError('live_discovery_failed', 'The LIVE discovery returned an unexpected response.');
  }
  const rooms: LiveChannel[] = [];
  for (const item of payload['rooms'] as unknown[]) {
    if (!isPlainRecord(item) || typeof item['uniqueId'] !== 'string' || typeof item['roomId'] !== 'string') continue;
    rooms.push({
      uniqueId: item['uniqueId'],
      roomId: item['roomId'],
      nickname: typeof item['nickname'] === 'string' ? item['nickname'] : '',
      title: typeof item['title'] === 'string' ? item['title'] : '',
      viewers: typeof item['viewers'] === 'number' && Number.isFinite(item['viewers']) ? item['viewers'] : 0,
    });
  }
  return {
    rooms,
    nextCursor: typeof payload['nextCursor'] === 'string' ? payload['nextCursor'] : null,
  };
}
