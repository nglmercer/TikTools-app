/**
 * Minimal newline-delimited JSON-RPC client for the local control socket,
 * scoped to what the dev loop needs: fire one method, read one response,
 * close. The full client is the Rust `tiktools-client` crate; duplicating
 * it in TypeScript for a dev-script hook would be unjustified.
 */
import { createConnection } from 'node:net';
import { ipcEndpoint } from './dev-launch.ts';

let nextId = 1;

/** Calls one control method with a bounded wait. Never throws on a missing
 * host — dev watching must degrade silently when the desktop is still
 * starting or already stopping — but does throw on a method-level error so
 * a typo in the dev hook stays visible. */
export async function callDevControl(method: string, params: Record<string, unknown>, timeoutMs = 3000): Promise<void> {
  const path = ipcEndpoint();
  await new Promise<void>((resolve, reject) => {
    const socket = createConnection(path);
    let buffer = '';
    const timer = setTimeout(() => {
      socket.destroy();
      resolve(); // Host too busy or absent: the reload signal is advisory.
    }, timeoutMs);
    socket.on('connect', () => {
      socket.write(`${JSON.stringify({ id: nextId++, method, params })}\n`);
    });
    socket.on('data', (chunk) => {
      buffer += chunk.toString('utf8');
      const newline = buffer.indexOf('\n');
      if (newline === -1) return;
      clearTimeout(timer);
      socket.destroy();
      try {
        const frame = JSON.parse(buffer.slice(0, newline)) as { error?: { message?: string } };
        if (frame.error) reject(new Error(frame.error.message ?? `${method} failed`));
        else resolve();
      } catch {
        resolve(); // Unparseable frames lose nothing: the signal is advisory.
      }
    });
    socket.on('error', () => {
      clearTimeout(timer);
      resolve(); // No host yet: the next change re-notifies anyway.
    });
  });
}
