import { enableAutoUnmount, flushPromises } from '@vue/test-utils';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import GuideButton from '../../../../../../src/web/features/guided-help/ui/GuideButton.vue';
import { activateLocale } from '@/shared/i18n/i18n.ts';
import { tourCatalogs } from '../../../../../../src/web/features/guided-help/catalogs';
import { rectList } from '../../../../support/dom.ts';
import { mountGuideScope, mountGuideTargets, removeGuideFixtures } from '../support/dom.ts';
import { defined } from '../../../../../shared/index.ts';

type TestConfig = Record<string, unknown> & {
  onDestroyed?: () => void;
  allowKeyboardControl?: boolean
};
const fake = vi.hoisted(() => {
  let config: TestConfig = {};
  const engine = {
    setSteps: vi.fn<(steps: Array<{
      element: Element;
      popover: { description: string }
    }>) => void>(),
    drive: vi.fn(),
    getConfig: () => config,
    setConfig: vi.fn((next: TestConfig) => { config = next; }),
    destroy: vi.fn(() => config.onDestroyed?.()),
  };
  return {
    engine,
    driver: vi.fn((options: TestConfig) => {
      config = options;
      return engine;
    }),
    config: () => config,
  };
});
vi.mock('../../../../../../src/web/features/guided-help/model/tour-driver.ts', () => ({ createTourDriver: fake.driver }));
enableAutoUnmount(afterEach);
beforeEach(() => {
  vi.clearAllMocks();
  sessionStorage.clear();
  vi.spyOn(HTMLElement.prototype, 'getClientRects').mockImplementation(function (this: HTMLElement) {
    return this.isConnected ? rectList(new DOMRect(0, 0, 120, 30)) : rectList();
  });
});
afterEach(() => { removeGuideFixtures(); });
afterEach(async () => { await activateLocale('en'); });

for (const locale of ['zh', 'ja'] as const) it(`uses the ${locale} catalog for native guide labels and Driver controls`, async () => {
  await activateLocale(locale);
  const root = mountGuideTargets('points', ['points-rules', 'points-leaderboard'], 'section');
  const wrapper = mountWithPlugins(GuideButton, { attachTo: root, props: { tour: 'points', taskState: { 'points.reviewed': false } } });
  expect(wrapper.get('button').attributes('aria-label')).toContain(tourCatalogs[locale].points.rules.title);
  await wrapper.get('button').trigger('click');
  await vi.dynamicImportSettled();
  await flushPromises();
  expect(fake.config().nextBtnText).toBe(tourCatalogs[locale].controls.next);
  wrapper.unmount();
});

async function mountGuide() {
  const root = mountGuideScope('test', '<button id="one">First</button><button id="two">Second</button><button id="disabled" disabled>Disabled</button>');
  const wrapper = mountWithPlugins(GuideButton, {
    attachTo: root,
    props: {
      id: 'test-v1',
      steps: [
        { id: 'one', selector: '#one', title: 'First', description: '<safe>' },
        { id: 'disabled', selector: '#disabled', title: 'Unavailable', description: '' },
        { id: 'absent', selector: '#absent', title: 'Absent', description: '' },
      ],
    },
  });
  return { wrapper, root };
}
async function open(wrapper: Awaited<ReturnType<typeof mountGuide>>['wrapper']) {
  await wrapper.get('button').trigger('click');
  await vi.dynamicImportSettled();
  await flushPromises();
}
it('loads the tour only when requested, skips unavailable controls and escapes text', async () => {
  const { wrapper, root } = await mountGuide();
  expect(fake.driver).not.toHaveBeenCalled();
  await open(wrapper);
  const steps = defined(fake.engine.setSteps.mock.calls[0])[0];
  expect(steps).toHaveLength(1);
  expect(defined(steps[0]).element).toBe(root.querySelector('#one'));
  expect(defined(steps[0]).popover.description).toBe('&lt;safe&gt;');
  expect(fake.config().allowKeyboardControl).toBe(true);
});
it('tracks a completed application action through props and cleans up on unmount', async () => {
  const { wrapper, root } = await mountGuide();
  await open(wrapper);
  await wrapper.setProps({ steps: [{ id: 'two', selector: '#two', title: 'Second', description: 'Ready' }] });
  await flushPromises();
  expect(defined(defined(fake.engine.setSteps.mock.lastCall)[0][0]).element).toBe(root.querySelector('#two'));
  wrapper.unmount();
  expect(fake.engine.destroy).toHaveBeenCalled();
});
it('closes the tour when a native dialog opens so it cannot trap focus behind the dialog', async () => {
  const { wrapper, root } = await mountGuide();
  await open(wrapper);
  const dialog = document.createElement('dialog');
  root.append(dialog);
  dialog.setAttribute('open', '');
  await flushPromises();
  expect(fake.engine.destroy).toHaveBeenCalled();
});
it('starts an explicit versioned tour without requiring legacy steps and completes only from task state', async () => {
  const root = mountGuideTargets('points', ['points-rules', 'points-leaderboard'], 'section');
  const wrapper = mountWithPlugins(GuideButton, { attachTo: root, props: { tour: 'points', taskState: { 'points.reviewed': false } } });
  expect(fake.driver).not.toHaveBeenCalled();
  expect(wrapper.get('button').attributes('data-guide-tour')).toBe('points');
  await wrapper.get('button').trigger('click');
  await vi.dynamicImportSettled();
  await flushPromises();
  expect(fake.engine.setSteps).toHaveBeenCalled();
  expect(wrapper.get('button').attributes('aria-label')).toContain('Review earning rules');
  await wrapper.setProps({ taskState: { 'points.reviewed': true } });
  await flushPromises();
  expect(fake.engine.destroy).toHaveBeenCalled();
  expect(JSON.parse(sessionStorage.getItem('tiktools.guide.tour.points.v1') ?? 'null').status).toBe('completed');
  expect(sessionStorage.getItem('tiktools.guide.inline')).toBeNull();
});
