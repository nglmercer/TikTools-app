import { describe, expect, it } from 'vitest';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { useCloudOverlayStore } from '../../../../../../src/web/entities/overlay/model/cloud-overlay-store.ts';
import { RPC, defined } from '../../../../../shared/index.ts';
import { propertyOf } from '../../../../support/json.ts';

const id = '3f2c9a1e-8b7d-4c6e-9a0b-1d2e3f4a5b6c';

describe('overlay store', () => {
  it('refuses to save a document the schema rejects, without a request', async () => {
    const { client, calls } = createFakeControlClient(() => { throw new Error('unexpected'); });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('gift', '');
    expect(await overlay.save()).toBe(false);
    expect(calls).toHaveLength(0);
  });

  it('creates a new overlay, then revises it with the revision it holds', async () => {
    const { client, calls } = createFakeControlClient((method) => {
      if (method === RPC.bundlesOverlaysCreate) return { id, revision: 1, status: 'draft', schemaVersion: 1 };
      if (method === 'bundles.overlays.revise') return { id, revision: 2, status: 'draft' };
      throw new Error(method);
    });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('chat', 'Chat');
    expect(await overlay.save()).toBe(true);
    expect(overlay.revision).toBe(1);
    overlay.add('text');
    expect(await overlay.save()).toBe(true);
    expect(calls.at(-1)?.method).toBe('bundles.overlays.revise');
    expect(calls.at(-1)?.params).toMatchObject({ id, expectedRevision: 1 });
    expect(overlay.revision).toBe(2);
  });

  it('declares the live-read capability on the saved document when an avatar reads the stream', async () => {
    const { client, calls } = createFakeControlClient(() => ({ id, revision: 1, status: 'draft', schemaVersion: 1 }));
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('follow', 'Follow');
    overlay.add('avatar');
    expect(await overlay.save()).toBe(true);
    expect(propertyOf(propertyOf(defined(calls[0]).params, 'document'), 'capabilities')).toEqual(['live.read']);
  });

  it('copies the draft as an OBS URL payload and refuses one that does not fit', async () => {
    const { client, calls } = createFakeControlClient((method) => {
      if (method === 'widgets.copyCloudOverlayUrl') return { ok: true };
      throw new Error(method);
    });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('chat', 'Chat');
    overlay.add('text');
    expect(await overlay.copyObsUrl()).toBe(true);
    expect(overlay.copied).toBe(true);
    expect(calls.at(-1)?.method).toBe('widgets.copyCloudOverlayUrl');
    expect(calls.at(-1)?.params).toMatchObject({ id: 'draft-r0' });
    const before = calls.length;
    overlay.add('text');
    overlay.patch(defined(overlay.draft.elements[1]).id, { width: 0 });
    expect(await overlay.copyObsUrl()).toBe(false);
    expect(calls.length).toBe(before);
  });

  it('undoes and redoes element changes', () => {
    const { client } = createFakeControlClient(() => { throw new Error('unexpected'); });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('chat', 'Chat');
    expect(overlay.dirty).toBe(false);
    overlay.add('text');
    expect(overlay.draft.elements).toHaveLength(1);
    expect(overlay.dirty).toBe(true);
    expect(overlay.canUndo).toBe(true);
    overlay.undo();
    expect(overlay.draft.elements).toHaveLength(0);
    expect(overlay.canRedo).toBe(true);
    overlay.redo();
    expect(overlay.draft.elements).toHaveLength(1);
  });

  it('discards unsaved edits back to the last saved document', async () => {
    const { client } = createFakeControlClient(() => ({ id, revision: 1, status: 'draft', schemaVersion: 1 }));
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('chat', 'Chat');
    overlay.add('text');
    expect(await overlay.save()).toBe(true);
    expect(overlay.dirty).toBe(false);
    overlay.add('avatar');
    expect(overlay.dirty).toBe(true);
    overlay.discard();
    expect(overlay.draft.elements).toHaveLength(1);
    expect(overlay.dirty).toBe(false);
  });

  it('selects the added element and reorders elements as layers', () => {
    const { client } = createFakeControlClient(() => { throw new Error('unexpected'); });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('gift', 'Gift');
    overlay.add('text');
    overlay.add('avatar');
    const [text, avatar] = overlay.draft.elements;
    expect(overlay.selectionId).toBe(defined(avatar).id);
    overlay.move(defined(avatar).id, -1);
    expect(overlay.draft.elements.map((element) => element.id)).toEqual([defined(avatar).id, defined(text).id]);
    overlay.moveTo(defined(avatar).id, 1);
    expect(overlay.draft.elements.map((element) => element.id)).toEqual([defined(text).id, defined(avatar).id]);
    overlay.remove(defined(avatar).id);
    expect(overlay.selectionId).toBe(defined(text).id);
  });
});

describe('overlay canvas editing', () => {
  function editor() {
    const { client } = createFakeControlClient(() => { throw new Error('unexpected'); });
    const overlay = createStoreHarness(client).use(() => useCloudOverlayStore());
    overlay.startNew('gift', 'Gift');
    return overlay;
  }

  it('selects several elements and keeps the last one primary', () => {
    const overlay = editor();
    overlay.add('text');
    const first = defined(overlay.draft.elements[0]).id;
    overlay.add('avatar');
    const second = defined(overlay.draft.elements[1]).id;
    overlay.select(first, true);
    expect(overlay.selectionIds).toEqual([second, first]);
    expect(overlay.selectionId).toBe(first);
    expect(overlay.selectedElements).toHaveLength(2);
    overlay.select(first, true);
    expect(overlay.selectionIds).toEqual([second]);
  });

  it('aligns the selection as one undoable step', () => {
    const overlay = editor();
    overlay.add('text');
    overlay.add('text');
    const [first, second] = overlay.draft.elements;
    overlay.patch(defined(first).id, { x: 100 });
    overlay.patch(defined(second).id, { x: 300 });
    overlay.select(defined(first).id);
    overlay.select(defined(second).id, true);
    overlay.align('left');
    expect(overlay.draft.elements.map((element) => element.x)).toEqual([100, 100]);
    overlay.undo();
    expect(overlay.draft.elements.map((element) => element.x)).toEqual([100, 300]);
  });

  it('distributes three elements with equal gaps', () => {
    const overlay = editor();
    overlay.add('text');
    overlay.add('text');
    overlay.add('text');
    overlay.draft.elements.forEach((element, index) => overlay.patch(element.id, { x: index === 1 ? 100 : index * 200 }));
    overlay.select(null);
    for (const element of overlay.draft.elements) overlay.select(element.id, true);
    overlay.distribute('x');
    expect(overlay.draft.elements.map((element) => element.x)).toEqual([0, 200, 400]);
  });

  it('applies many boxes as one history entry', () => {
    const overlay = editor();
    overlay.add('text');
    overlay.add('text');
    const [first, second] = overlay.draft.elements;
    const initial = overlay.draft.elements.map((element) => [element.x, element.y]);
    overlay.patchMany({ [defined(first).id]: { x: 10 }, [defined(second).id]: { y: 20 } });
    expect(overlay.draft.elements.map((element) => [element.x, element.y])).toEqual([
      [10, initial[0]?.[1]],
      [initial[1]?.[0], 20],
    ]);
    overlay.undo();
    expect(overlay.draft.elements.map((element) => [element.x, element.y])).toEqual(initial);
  });
});
