import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createApp } from 'vue';
import { ControlCallError } from '@/shared/api/control-client.ts';
import { controlClientKey } from '@/shared/api/use-control-client.ts';
import { createFakeControlClient } from '@/shared/lib/testing/fake-control-client.ts';
import { STARTING_RETRIES, STARTING_RETRY_MS, useOverlaysStore } from '../../../../../../src/web/entities/overlay/model/overlays-store.ts';
import { RPC } from '../../../../../shared/index.ts';

function setup(handler: (method: string) => unknown) {
  const { client, calls } = createFakeControlClient((method) => handler(method));
  const app = createApp({ render: () => null });
  const pinia = createPinia();
  app.use(pinia);
  app.provide(controlClientKey, client);
  setActivePinia(pinia);
  const store = app.runWithContext(() => useOverlaysStore());
  return { store, calls };
}

const giftDocument = {
  id: 'doc-1',
  title: 'Gift alert',
  behavior: { type: 'gift-combo', visibleMs: 4000, comboTimeoutMs: 8000, minDiamonds: 1 },
  template: '<template><p>{{ name }}</p></template>',
  css: '',
  updatedAt: 7,
};

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe('overlays store', () => {
  it('stores the parsed gateway status', async () => {
    const { store, calls } = setup(() => ({ state: 'ready', port: 19999, error: null }));
    await store.refresh();
    expect(calls).toEqual([{ method: RPC.widgetsStatus, params: {} }]);
    expect(store.status).toEqual({ state: 'ready', port: 19999, error: null });
    expect(store.refreshing).toBe(false);
  });

  it('keeps the last status and reports failures', async () => {
    const { store } = setup(() => {
      throw new ControlCallError('x', 'boom');
    });
    await store.refresh();
    expect(store.status).toBeNull();
    expect(store.statusError).toBe('boom');
  });

  it('re-probes a starting gateway a bounded number of times', async () => {
    const { store, calls } = setup(() => ({ state: 'starting', port: 17452 }));
    await store.refresh();
    for (let attempt = 0; attempt < STARTING_RETRIES + 2; attempt += 1) await vi.advanceTimersByTimeAsync(STARTING_RETRY_MS);
    expect(calls).toHaveLength(STARTING_RETRIES + 1);
    store.dispose();
  });

  it('loads document summaries and opens one for editing', async () => {
    const { store } = setup((method) => {
      if (method === 'widgets.documentsList') {
        return [{ id: 'doc-1', title: 'Gift alert', behaviorType: 'gift-combo', updatedAt: 7 }];
      }
      if (method === 'widgets.documentsGet') return giftDocument;
      return {};
    });
    await store.loadDocuments();
    expect(store.documents).toEqual([
      { id: 'doc-1', title: 'Gift alert', behaviorType: 'gift-combo', hasScript: false, updatedAt: 7 },
    ]);
    await expect(store.openDocument('doc-1')).resolves.toBe(true);
    expect(store.current?.template).toContain('{{ name }}');
  });

  it('saves the draft through the host and keeps its diagnostics', async () => {
    const { store, calls } = setup((method) => {
      if (method === 'widgets.documentsSave') {
        return { id: 'doc-1', diagnostics: [{ message: 'bad expression', line: 3, column: 5 }], updatedAt: 9 };
      }
      return {};
    });
    store.current = { ...giftDocument, behavior: { ...giftDocument.behavior } };
    await expect(store.saveCurrent()).resolves.toBe(true);
    expect(store.diagnostics).toEqual([{ message: 'bad expression', line: 3, column: 5 }]);
    expect(store.current?.updatedAt).toBe(9);
    expect(calls).toEqual([
      {
        method: 'widgets.documentsSave',
        params: {
          id: 'doc-1',
          title: 'Gift alert',
          behavior: giftDocument.behavior,
          template: giftDocument.template,
        },
      },
    ]);
  });

  it('delegates copying the document url to the host', async () => {
    const { store, calls } = setup((method) => {
      if (method === 'widgets.copyDocumentUrl') return { ok: true };
      return {};
    });
    store.current = { ...giftDocument, behavior: { ...giftDocument.behavior } };
    await expect(store.copyCurrentUrl()).resolves.toEqual({ ok: true, message: '' });
    expect(calls).toEqual([{ method: 'widgets.copyDocumentUrl', params: { id: 'doc-1' } }]);
  });

  it('backs up a scripted document like any other', async () => {
    const { store, calls } = setup((method) => {
      if (method === RPC.bundlesOverlaysCreate) return { id: 'ov-1', revision: 1 };
      return {};
    });
    store.current = {
      ...giftDocument,
      behavior: { ...giftDocument.behavior },
      template: '<script setup>const x = 1</script><template><p>hi</p></template>',
    };
    const outcome = await store.publishBackup();
    expect(outcome.ok).toBe(true);
    expect(calls).toEqual([
      {
        method: RPC.bundlesOverlaysCreate,
        params: {
          document: {
            title: 'Gift alert',
            behavior: giftDocument.behavior,
            template: '<script setup>const x = 1</script><template><p>hi</p></template>',
          },
        },
      },
    ]);
  });

  it('duplicates another document by id without switching to it', async () => {
    const { store, calls } = setup((method) => {
      if (method === 'widgets.documentsGet') return giftDocument;
      if (method === 'widgets.documentsSave') return { id: 'doc-copy', diagnostics: [], updatedAt: 10 };
      if (method === 'widgets.documentsList') return [];
      return {};
    });
    store.current = { ...giftDocument, behavior: { ...giftDocument.behavior } };
    await expect(store.duplicateDocumentById('doc-1')).resolves.toBe(true);
    const saved = calls.find((call) => call.method === 'widgets.documentsSave');
    expect(saved?.params).toEqual({
      title: 'Gift alert copy',
      behavior: giftDocument.behavior,
      template: giftDocument.template,
    });
    // The open editor stays on the original document.
    expect(store.current?.id).toBe('doc-1');
  });

  it('deletes a background document without disturbing the open one', async () => {
    const { store, calls } = setup((method) => {
      if (method === 'widgets.documentsList') {
        return [{ id: 'doc-1', title: 'Gift alert', behaviorType: 'gift-combo', updatedAt: 7 }];
      }
      return { ok: true };
    });
    store.current = { ...giftDocument, behavior: { ...giftDocument.behavior } };
    await expect(store.deleteDocumentById('doc-2')).resolves.toBe(true);
    expect(calls.find((call) => call.method === 'widgets.documentsDelete')?.params).toEqual({ id: 'doc-2' });
    expect(store.current?.id).toBe('doc-1');
    expect(calls.some((call) => call.method === 'widgets.documentsGet')).toBe(false);
  });

  it('reports copy failures without token material', async () => {
    const { store } = setup(() => {
      throw new ControlCallError('unavailable', 'no widget credential is stored');
    });
    store.current = { ...giftDocument, behavior: { ...giftDocument.behavior } };
    await expect(store.copyCurrentUrl()).resolves.toEqual({ ok: false, message: 'no widget credential is stored' });
  });
});
