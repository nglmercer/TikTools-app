import { realpath } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';

export const STATIC_MIME: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.wasm': 'application/wasm',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.txt': 'text/plain; charset=utf-8',
};

export type StaticServerOptions = {
  root: string;
  port: number;
  hostname?: string;
  base?: string;
  redirectRootToBase?: boolean;
  allowedTopLevels?: readonly string[];
  mime?: Record<string, string>;
  headers?: Record<string, string>;
  rootIndex?: string;
};

/** Serve one immutable artifact tree on loopback with symlink and traversal protection. */
export async function serveStaticFiles(options: StaticServerOptions) {
  const root = await realpath(resolve(options.root));
  const hostname = options.hostname ?? '127.0.0.1';
  const base = options.base ?? '/';
  if (!Number.isInteger(options.port) || options.port < 1 || options.port > 65535) {
    throw new Error('Invalid static server port.');
  }
  const mime = { ...STATIC_MIME, ...(options.mime ?? {}) };
  return Bun.serve({
    hostname,
    port: options.port,
    async fetch(request) {
      if (request.method !== 'GET' && request.method !== 'HEAD') return new Response('method not allowed', { status: 405 });
      const url = new URL(request.url);
      if (options.redirectRootToBase && url.pathname === '/' && base !== '/') {
        return Response.redirect(new URL(base, url), 302);
      }
      if (!url.pathname.startsWith(base)) return new Response('not found', { status: 404 });
      let path: string;
      try {
        path = decodeURIComponent(url.pathname.slice(base.length));
      } catch {
        return new Response('bad path', { status: 400 });
      }
      if (path === '' && options.rootIndex) path = options.rootIndex;
      else if (path.endsWith('/') || path === '') path += 'index.html';
      const segments = path.split('/').filter((segment) => segment !== '');
      if (segments.some((segment) => segment === '.' || segment === '..' || segment.includes('\\'))) {
        return new Response('not found', { status: 404 });
      }
      if (options.allowedTopLevels && !options.allowedTopLevels.includes(segments[0] ?? '')) {
        return new Response('not found', { status: 404 });
      }
      const candidate = resolve(root, ...segments);
      if (!candidate.startsWith(root + sep)) return new Response('not found', { status: 404 });
      try {
        const actual = await realpath(candidate);
        if (!actual.startsWith(root + sep)) return new Response('not found', { status: 404 });
        const file = Bun.file(actual);
        if (!await file.exists()) return new Response('not found', { status: 404 });
        return new Response(file, {
          headers: {
            'content-type': mime[extname(actual)] ?? 'application/octet-stream',
            'cache-control': 'no-store',
            ...(options.headers ?? {}),
          },
        });
      } catch {
        return new Response('not found', { status: 404 });
      }
    },
  });
}
