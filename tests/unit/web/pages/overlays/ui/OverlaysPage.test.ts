import { translator } from '@/shared/i18n/test-message.ts';
import { enableAutoUnmount, flushPromises } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';
import { createFakeControlClient, createStoreHarness } from '@/shared/lib/testing/fake-control-client.ts';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import OverlaysPage from '../../../../../../src/web/pages/overlays/ui/OverlaysPage.vue';
import { RPC, defined } from '../../../../../shared/index.ts';

const t = translator();

enableAutoUnmount(afterEach);

beforeEach(() => {
  localStorage.clear();
});

const giftDocument = {
  id: 'doc-1',
  title: 'Gift alert',
  behavior: { type: 'gift-combo', visibleMs: 4000, comboTimeoutMs: 8000, minDiamonds: 1 },
  template: '<template><p>{{ name }}</p></template>',
  updatedAt: 7,
};

const chatDocument = {
  id: 'doc-2',
  title: 'Chat message',
  behavior: { type: 'chat-list', limit: 6 },
  template: '<template><p>{{ message }}</p></template>',
  updatedAt: 8,
};

async function mountPage() {
  const { client, calls } = createFakeControlClient((method, params) => {
    if (method === RPC.widgetsStatus) return { state: 'ready', port: 19999, error: null };
    if (method === 'widgets.documentsList') {
      return [
        { id: 'doc-1', title: 'Gift alert', behaviorType: 'gift-combo', updatedAt: 7 },
        { id: 'doc-2', title: 'Chat message', behaviorType: 'chat-list', updatedAt: 8 },
      ];
    }
    if (method === 'widgets.documentsGet') {
      return String(params?.id) === 'doc-2' ? chatDocument : giftDocument;
    }
    if (method === 'widgets.documentsSave') {
      const template = String(params?.template ?? '');
      const diagnostics = template.includes('badCall') ? [{ message: 'bad expression', line: 1, column: 3 }] : [];
      return { id: 'doc-1', diagnostics, updatedAt: 9 };
    }
    if (method === 'widgets.copyDocumentUrl') return { ok: true };
    return { ok: true };
  });
  const stores = createStoreHarness(client);
  const wrapper = mountWithPlugins(OverlaysPage, { attachTo: document.body, global: { plugins: stores.plugins } });
  await flushPromises();
  return { wrapper, calls };
}

type Wrapper = Awaited<ReturnType<typeof mountPage>>['wrapper'];

function buttonByText(wrapper: Wrapper, text: string) {
  return defined(wrapper.findAll('button').find((button) => button.text().trim() === text));
}

async function editTemplate(wrapper: Wrapper, value: string) {
  await wrapper.get('textarea').setValue(value);
  await nextTick();
}

describe('OverlaysPage', () => {
  it('lists local documents and opens the first one in the editor', async () => {
    const { wrapper } = await mountPage();
    expect(wrapper.text()).toContain('Gift alert');
    expect(wrapper.text()).toContain('Chat message');
    expect(wrapper.get('textarea').element).toHaveProperty('value', giftDocument.template);
    await vi.waitFor(() => {
      expect(wrapper.text()).toContain('Viewer Name');
    });
  });

  it('saves template edits through the host', async () => {
    const { wrapper, calls } = await mountPage();
    await editTemplate(wrapper, `${giftDocument.template} edited`);
    await buttonByText(wrapper, t('overlays.editor.save')).trigger('click');
    await flushPromises();
    const saved = calls.find((call) => call.method === 'widgets.documentsSave');
    expect(saved?.params?.id).toBe('doc-1');
    expect(String(saved?.params?.template)).toContain('edited');
    expect(wrapper.text()).toContain(t('overlays.editor.saved'));
  });

  it('shows template diagnostics returned by the host', async () => {
    const { wrapper } = await mountPage();
    await editTemplate(wrapper, '<template><p>{{ badCall() }}</p></template>');
    await buttonByText(wrapper, t('overlays.editor.save')).trigger('click');
    await flushPromises();
    expect(wrapper.text()).toContain(t('overlays.documents.diagnostics'));
    expect(wrapper.text()).toContain('bad expression');
  });

  it('copies the document url through the host', async () => {
    const { wrapper, calls } = await mountPage();
    await buttonByText(wrapper, t('overlays.source.copy')).trigger('click');
    await flushPromises();
    expect(calls.find((call) => call.method === 'widgets.copyDocumentUrl')?.params).toEqual({ id: 'doc-1' });
    expect(buttonByText(wrapper, t('overlays.source.copied')).exists()).toBe(true);
  });

  it('asks before switching away from unsaved changes', async () => {
    const { wrapper } = await mountPage();
    await editTemplate(wrapper, `${giftDocument.template} edited`);
    const chatItem = defined(wrapper.findAll('button').find((button) => button.text().includes('Chat message')));
    await chatItem.trigger('click');
    await flushPromises();
    expect(document.body.textContent).toContain(t('overlays.editor.discardTitle'));
    const discardLabel = t('overlays.editor.discardConfirm');
    const discard = defined(
      Array.from(document.querySelectorAll<HTMLButtonElement>('button')).find((button) => button.textContent?.trim() === discardLabel),
    );
    discard.click();
    await nextTick();
    await flushPromises();
    expect(wrapper.get('textarea').element).toHaveProperty('value', chatDocument.template);
  });
});
