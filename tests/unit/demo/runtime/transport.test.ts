import { describe, expect, it } from 'vitest';
import { callWithMeta, createControlClient } from '@/shared/api/control-client.ts';
import { createDemoTransport, demoMethod, objectParams } from '../../../../src/web/demo/runtime/transport.ts';
import { ERROR_CODE, RPC } from '../../../shared/index.ts';

interface DemoReplyError {
  code: string;
}

interface DemoReplyResponse {
  jsonrpc: string;
  id: string;
  result?: unknown;
  error?: DemoReplyError;
}

interface DemoReply {
  response: DemoReplyResponse;
}

describe('demo ControlTransport protocol', () => {
  it('answers the client ID in the real rpc-response envelope with typed metadata', async () => {
    const peer = createDemoTransport({
      'sample.read': demoMethod('Read fixture', objectParams, () => ({
        result: { value: 7 },
        meta: { resourceVersions: [{ kind: 'sample', id: 'one', scope: 'demo', revision: '1' }] },
      })),
    });
    const client = createControlClient({ transport: peer.transport, timeoutMs: 1000 });
    client.attach();
    expect(await callWithMeta(client, 'sample.read', {})).toEqual({
      result: { value: 7 },
      meta: { resourceVersions: [{ kind: 'sample', id: 'one', scope: 'demo', revision: '1' }] },
    });
    expect(client.diagnostics?.().pending).toBe(0);
    client.detach();
  });
  it('answers asynchronous methods through the same correlated response envelope', async () => {
    const peer = createDemoTransport({
      'sample.async': demoMethod('Read asynchronous fixture', objectParams, async () => {
        await Promise.resolve();
        return { result: { value: 8 } };
      }),
    });
    const client = createControlClient({ transport: peer.transport, timeoutMs: 1000 });
    client.attach();
    expect(await client.call('sample.async', {})).toEqual({ value: 8 });
    expect(client.diagnostics?.().pending).toBe(0);
    client.detach();
  });
  it('discovers exactly the registered methods and rejects unsupported effects immediately', async () => {
    const peer = createDemoTransport({ 'sample.read': demoMethod('Read fixture', objectParams, () => ({ result: null })) });
    const client = createControlClient({ transport: peer.transport, timeoutMs: 1000 });
    client.attach();
    const discovery = await client.call<{ methods: Array<{ name: string }> }>(RPC.rpcDiscover);
    expect(discovery.methods.map((method) => method.name).sort()).toEqual([RPC.rpcDiscover, 'sample.read']);
    await expect(client.call('shell.run', { command: 'anything' })).rejects.toMatchObject({ code: ERROR_CODE.methodNotFound });
    await expect(client.call('__proto__')).rejects.toMatchObject({ code: ERROR_CODE.methodNotFound });
    expect(client.diagnostics?.().pending).toBe(0);
    client.detach();
  });
  it('queues a bootstrap response until attached and clears callbacks and pending calls at detach', async () => {
    const peer = createDemoTransport({ 'sample.read': demoMethod('Read fixture', objectParams, () => ({ result: true })) });
    const client = createControlClient({ transport: peer.transport, timeoutMs: 1000 });
    const waiting = client.call('sample.read');
    expect(peer.diagnostics().queuedResponses).toBe(1);
    client.attach();
    expect(await waiting).toBe(true);
    const cancelled = client.call('sample.read');
    client.detach();
    await expect(cancelled).rejects.toMatchObject({ code: 'transport' });
    await Promise.resolve();
    expect(peer.diagnostics()).toMatchObject({ queuedResponses: 0, callbacks: 0, detached: true });
    expect(client.diagnostics?.().pending).toBe(0);
  });
  it('delivers events to the existing client topic subscription without a native IPC global', async () => {
    const peer = createDemoTransport({});
    const client = createControlClient({ transport: peer.transport });
    client.attach();
    const values: unknown[] = [];
    const stop = client.onTopic('demo.event', (value) => values.push(value));
    peer.emitTopic('demo.event', { count: 1 });
    await Promise.resolve();
    expect(values).toEqual([{ count: 1 }]);
    stop();
    client.detach();
  });
  it('forwards valid request metadata and rejects malformed fields', async () => {
    const seen: unknown[] = [];
    const peer = createDemoTransport({
      'sample.meta': demoMethod('Read request metadata', objectParams, (_params, meta) => {
        seen.push(meta);
        return { result: null };
      }),
    });
    const replies: DemoReply[] = [];
    peer.transport.attach((raw) => replies.push(JSON.parse(raw)), () => {}, () => {});
    const send = (id: string, meta: unknown) => peer.transport.send(JSON.stringify({ jsonrpc: '2.0', id, method: 'sample.meta', params: {}, meta }));
    send('valid', { expectedRevision: 'rev-1', commandId: 'cmd-1', hostInstanceId: 'host-1' });
    send('bad-type', { commandId: 42 });
    send('not-object', 'nope');
    send('unknown-field', { surprise: 'x' });
    await Promise.resolve();
    expect(seen).toEqual([{ expectedRevision: 'rev-1', commandId: 'cmd-1', hostInstanceId: 'host-1' }, {}]);
    const response = (id: string) => replies.find((reply) => reply.response.id === id)?.response;
    expect(response('valid')).toEqual({ jsonrpc: '2.0', id: 'valid', result: null });
    expect(response('bad-type')).toMatchObject({ id: 'bad-type', error: { code: 'invalid_request' } });
    expect(response('not-object')).toMatchObject({ id: 'not-object', error: { code: 'invalid_params' } });
    expect(response('unknown-field')).toEqual({ jsonrpc: '2.0', id: 'unknown-field', result: null });
    peer.transport.detach();
  });
});
