import { translator } from '@/shared/i18n/test-message.ts';
import { enableAutoUnmount, flushPromises } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { nextTick } from 'vue';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import OverlaysPage from '../../../../../../src/web/pages/overlays/ui/OverlaysPage.vue';
import { FIXTURE_ID, RPC, STORAGE_KEY, defined } from '../../../../../shared/index.ts';

const t = translator();

enableAutoUnmount(afterEach);

beforeEach(() => {
  localStorage.clear();
});

async function mountPage(announce: string[] = []) {
  const { client, calls } = createFakeControlClient((method) => {
    if (method === RPC.rpcDiscover) return { methods: announce.map((name) => ({ name })) };
    if (method === 'widgets.status') return { state: 'ready', port: 19999, error: null };
    if (method === RPC.appStateGet) return { state: { 'widgets.design.follow': '{"radius":24}' } };
    if (method === 'widgets.copyObsUrl') return { ok: true };
    return { ok: true };
  });
  const stores = createStoreHarness(client);
  if (announce.length > 0) await stores.use(() => useCapabilityStore()).refresh(FIXTURE_ID.testHost);
  const wrapper = mountWithPlugins(OverlaysPage, { attachTo: document.body, global: { plugins: stores.plugins } });
  await flushPromises();
  return { wrapper, calls };
}

type Wrapper = Awaited<ReturnType<typeof mountPage>>['wrapper'];

function buttonByText(wrapper: Wrapper, text: string) {
  return defined(wrapper.findAll('button').find((button) => button.text() === text));
}

async function selectKind(wrapper: Wrapper, name: string) {
  // The kind picker became the widget list: pressing an item selects it and
  // deploys the editor panel (Proposal 1 layout).
  const item = defined(wrapper.findAll('.overlays-page__widget-item').find((button) => button.text().includes(name)));
  await item.trigger('click');
}

async function openPropiedades(wrapper: Wrapper) {
  const tab = defined(
    wrapper.findAll('.overlay-editor-panel button').find((button) => button.text().trim() === t('overlays.editor.title')),
  );
  await tab.trigger('click');
}

describe('OverlaysPage', () => {
  it('shows the gateway status and the redacted source url', async () => {
    const { wrapper } = await mountPage();
    expect(wrapper.get('.overlays-page__gateway-btn').attributes('aria-label')).toContain('Ready on port 19999');
    expect(wrapper.get<HTMLInputElement>('#overlay-source-url').element.value).toBe(
      'http://127.0.0.1:19999/widgets/follow/#token=••••••••',
    );
  });

  it('does not expose the obsolete portable package dialog', async () => {
    const { wrapper } = await mountPage();
    expect(wrapper.text()).not.toContain(t('overlays.portablePackages'));
    expect(wrapper.find('.overlays-page__portable').exists()).toBe(false);
  });

  it('offers the Cloud area only when the host announces overlays or packages', async () => {
    const { wrapper } = await mountPage();
    expect(wrapper.find('button[aria-label="Cloud"]').exists()).toBe(false);
    const packages = await mountPage([RPC.bundlesPackagesPreflight]);
    expect(packages.wrapper.find('button[aria-label="Cloud"]').exists()).toBe(true);
  });

  it('opens the overlay library in a modal and returns to the retained design', async () => {
    const { wrapper } = await mountPage([RPC.bundlesOverlaysCreate, RPC.bundlesPackagesPreflight]);
    const source = wrapper.get<HTMLInputElement>('#overlay-source-url').element.value;
    await wrapper.get('button[aria-label="Cloud"]').trigger('click');
    expect(wrapper.get('dialog.overlay-library').attributes('open')).toBeDefined();
    expect(wrapper.findAll('.overlay-library__card')).toHaveLength(7);
    expect(wrapper.get('.overlays-page__workspace').isVisible()).toBe(true);
    await wrapper.get('.overlay-library button[aria-label="Close"]').trigger('click');
    expect(wrapper.find('.overlay-library__card').exists()).toBe(false);
    expect(wrapper.get<HTMLInputElement>('#overlay-source-url').element.value).toBe(source);
  });

  it('shows only the Cloud feature the host announced', async () => {
    const { wrapper } = await mountPage([RPC.bundlesPackagesPreflight]);
    await wrapper.get('button[aria-label="Cloud"]').trigger('click');
    expect(wrapper.find('.cloud-overlays').exists()).toBe(false);
    await buttonByText(wrapper, t('overlayLibrary.images')).trigger('click');
    expect(wrapper.find('.cloud-bundles').exists()).toBe(true);
  });

  it('filters library cards and opens the selected widget without losing the workspace', async () => {
    const { wrapper } = await mountPage([RPC.bundlesOverlaysCreate]);
    await wrapper.get('button[aria-label="Cloud"]').trigger('click');
    expect(buttonByText(wrapper, t('overlayLibrary.open')).attributes('disabled')).toBeDefined();
    await wrapper.get('.overlay-library input[type="search"]').setValue('gift');
    expect(wrapper.findAll('.overlay-library__card')).toHaveLength(1);
    await wrapper.get('.overlay-library__card').trigger('click');
    expect(buttonByText(wrapper, t('overlayLibrary.open')).attributes('disabled')).toBeUndefined();
    await buttonByText(wrapper, t('overlayLibrary.open')).trigger('click');
    expect(wrapper.find('.overlay-library__card').exists()).toBe(false);
    expect(wrapper.get<HTMLInputElement>('#overlay-source-url').element.value).toContain('/widgets/gift/');
  });

  it('clears selection when search hides the selected overlay', async () => {
    const { wrapper } = await mountPage([RPC.bundlesOverlaysCreate]);
    await wrapper.get('button[aria-label="Cloud"]').trigger('click');
    await defined(wrapper.findAll('.overlay-library__card')[0]).trigger('click');
    await wrapper.get('.overlay-library input[type="search"]').setValue('no matching widget');
    expect(wrapper.get('.overlay-library').text()).toContain(t('overlayLibrary.empty'));
    expect(buttonByText(wrapper, t('overlayLibrary.open')).attributes('disabled')).toBeDefined();
  });

  it('copies the source url through the host', async () => {
    const { wrapper, calls } = await mountPage();
    await buttonByText(wrapper, t('overlays.source.copy')).trigger('click');
    await flushPromises();
    expect(calls.find((call) => call.method === 'widgets.copyObsUrl')?.params).toEqual({ widget: 'follow' });
    expect(buttonByText(wrapper, 'Copied').exists()).toBe(true);
  });

  it('edits and saves the selected design', async () => {
    const { wrapper, calls } = await mountPage();
    expect(buttonByText(wrapper, t('overlays.editor.save')).attributes('disabled')).toBeDefined();
    await selectKind(wrapper, t('overlays.kinds.follow.name'));
    await openPropiedades(wrapper);
    await buttonByText(wrapper, t('overlays.editor.sections.card')).trigger('click');
    const shadow = defined(wrapper.findAll('.design-inspector input[type="checkbox"]')[0]);
    await shadow.setValue(false);
    expect(buttonByText(wrapper, t('overlays.editor.save')).attributes('disabled')).toBeUndefined();
    await buttonByText(wrapper, t('overlays.editor.save')).trigger('click');
    await flushPromises();
    const saved = calls.find((call) => call.method === RPC.appStateSet);
    expect(saved?.params).toMatchObject({ key: 'widgets.design.follow' });
    expect(JSON.parse(String(saved?.params?.value))).toMatchObject({ radius: 24 });
    expect(wrapper.text()).toContain(t('overlays.editor.saved'));
  });

  it('asks before switching away from unsaved changes', async () => {
    const { wrapper } = await mountPage();
    await selectKind(wrapper, t('overlays.kinds.follow.name'));
    await openPropiedades(wrapper);
    await buttonByText(wrapper, t('overlays.editor.sections.card')).trigger('click');
    await defined(wrapper.findAll('.design-inspector input[type="checkbox"]')[0]).setValue(false);
    await selectKind(wrapper, t('overlays.kinds.gift.name'));
    expect(document.body.textContent).toContain(t('overlays.editor.discardTitle'));
    defined(Array.from(document.querySelectorAll<HTMLButtonElement>('button')).find((button) => button.textContent?.trim() === 'Discard')).click();
    await nextTick();
    expect(wrapper.get<HTMLInputElement>('#overlay-source-url').element.value).toContain('/widgets/gift/');
  });

  it('switches directly when nothing changed and remembers the choice', async () => {
    const { wrapper } = await mountPage();
    await selectKind(wrapper, t('overlays.kinds.chat.name'));
    expect(wrapper.get<HTMLInputElement>('#overlay-source-url').element.value).toContain('/widgets/chat/');
    expect(JSON.parse(localStorage.getItem(STORAGE_KEY.viewState) ?? '{}').widgets).toEqual({ selectedKind: 'chat' });
  });
});
