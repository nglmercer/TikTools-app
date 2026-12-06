import { describe, expect, it } from 'vitest';
import { flushPromises } from '@vue/test-utils';
import { tourRegistry } from '../../../../../../src/web/features/guided-help/model/registry.ts';
import { tourCatalogs } from '../../../../../../src/web/features/guided-help/catalogs';
import { mountGuideTargets } from '../support/dom.ts';
import { RPC } from '../../../../../shared/index.ts';
import { setup, useCoordinatorHooks, type StepCopy } from '../support/coordinator-harness.ts';

useCoordinatorHooks();

describe('account and backup tour', () => {
  it('has text in every locale and steps through plan, create, tools and list', async () => {
    for (const catalog of Object.values(tourCatalogs)) {
      for (const step of tourRegistry.backup.steps) {
        const [group, key] = step.titleKey.split('.');
        const entry: StepCopy | undefined = Reflect.get(Reflect.get(catalog, group ?? ''), key ?? '');
        expect(entry, step.id).toBeDefined();
        expect(entry?.title, step.id).not.toBe('');
      }
    }
    const test = setup();
    const root = mountGuideTargets('account', tourRegistry.backup.steps.map((step) => step.target));
    const session = test.coordinator.startTour('backup', {
      scope: root,
      locale: 'en',
      signedIn: true,
      capabilities: [RPC.cloudPlanGet, 'cloud.backup.createNamed', RPC.cloudBackupList],
    });
    await flushPromises();
    expect(await session.ready).toBe(true);
    for (let index = 1; index < 4; index++) {
      test.next();
      await flushPromises();
      expect(session.active, `step ${index + 1}`).toBe(true);
    }
    session.stop();
  });


  it('refuses account-required tours unless the caller reports a signed-in account', async () => {
    for (const signedIn of [undefined, false, () => false] as const) {
      const test = setup();
      const root = mountGuideTargets('account', tourRegistry.backup.steps.map((step) => step.target));
      const session = test.coordinator.startTour('backup', {
        scope: root,
        locale: 'en',
        signedIn,
        capabilities: [RPC.cloudPlanGet, 'cloud.backup.createNamed', RPC.cloudBackupList],
      });
      await flushPromises();
      expect(await session.ready).toBe(false);
      expect(await session.done).toBe('unavailable');
      expect(test.loadDriver).not.toHaveBeenCalled();
      root.remove();
    }
  });

  it('keeps going when the feed stage target is missing instead of closing the tour', async () => {
    const test = setup();
    const root = mountGuideTargets('feed', ['feed-view', 'feed-filters', 'feed-controls']);
    const session = test.coordinator.startTour('feed', { scope: root, locale: 'en' });
    await flushPromises();
    expect(await session.ready).toBe(true);
    test.next();
    await flushPromises();
    test.next();
    await flushPromises();
    expect(session.active).toBe(true);
    expect(test.steps().filter((step) => {
      const element = step.element;
      const resolved = element instanceof Element ? element : typeof element === 'function' ? element() : undefined;
      return resolved instanceof HTMLButtonElement;
    }).length).toBe(3);
    session.stop();
  });
});
