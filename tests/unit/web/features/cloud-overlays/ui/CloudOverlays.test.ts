import { translator } from '@/shared/i18n/test-message.ts';
import { enableAutoUnmount, flushPromises } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import CloudOverlays from '../../../../../../src/web/features/cloud-overlays/ui/CloudOverlays.vue';

enableAutoUnmount(afterEach);

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

const t = translator();

function mountOverlays() {
  const { client } = createFakeControlClient((method) => {
    throw new Error(`unexpected ${method}`);
  });
  const stores = createStoreHarness(client);
  return mountWithPlugins(CloudOverlays, { attachTo: document.body, global: { plugins: stores.plugins } });
}

describe('CloudOverlays hint', () => {
  it('can be reached with the keyboard and shows its explanation on focus', async () => {
    const wrapper = mountOverlays();
    await flushPromises();
    const info = wrapper.get('.cloud-overlays__info');
    // Arrange: a keyboard user must be able to land on the icon, which a bare span would skip
    expect(info.attributes('tabindex')).toBe('0');
    expect(info.attributes('aria-label')).toBe(t('cloudOverlays.hint'));
    // Act: focusing the icon, as Tab does, instead of hovering it
    await info.trigger('focusin');
    vi.advanceTimersByTime(500);
    // Assert: the tooltip carries the same explanation
    expect(document.getElementById('app-tooltip')?.textContent).toBe(t('cloudOverlays.hint'));
  });
});
