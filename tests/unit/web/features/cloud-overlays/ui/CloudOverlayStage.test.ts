import { enableAutoUnmount } from '@vue/test-utils';
import { afterEach, describe, expect, it } from 'vitest';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import { addElement, emptyOverlay } from '../../../../../../src/shared/cloud-overlay-schema.ts';
import CloudOverlayStage from '../../../../../../src/web/features/cloud-overlays/ui/CloudOverlayStage.vue';
import { defined } from '../../../../../shared/index.ts';

enableAutoUnmount(afterEach);

function stage(selected = true) {
  const document = addElement(emptyOverlay('gift', 'Gift'), 'text');
  const initial = defined(document.elements[0]);
  const id = initial.id;
  const wrapper = mountWithPlugins(CloudOverlayStage, { props: { document, selectedIds: selected ? [id] : [] } });
  return { wrapper, id, x: initial.x, y: initial.y };
}

describe('CloudOverlayStage', () => {
  it('nudges the selection with the keyboard', async () => {
    const { wrapper, id, x, y } = stage();
    await wrapper.trigger('keydown', { key: 'ArrowRight' });
    expect(wrapper.emitted('patch')?.[0]?.[0]).toMatchObject({ [id]: { x: x + 1, y } });
  });

  it('selects the element under the pointer', async () => {
    const { wrapper, id } = stage(false);
    await wrapper.get(`[data-element-id="${id}"]`).trigger('pointerdown', { button: 0 });
    expect(wrapper.emitted('select')?.[0]).toEqual([id, false]);
  });

  it('removes the selection on Delete', async () => {
    const { wrapper, id } = stage();
    await wrapper.trigger('keydown', { key: 'Delete' });
    expect(wrapper.emitted('remove')?.[0]).toEqual([[id]]);
  });
});
