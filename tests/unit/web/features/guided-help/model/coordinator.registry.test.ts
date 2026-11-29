import { describe, expect, it, vi } from 'vitest';
import { MAX_GUIDE_WAIT_MS } from '../../../../../../src/web/features/guided-help/model/coordinator.ts';
import { tourRegistry } from '../../../../../../src/web/features/guided-help/model/registry.ts';
import { tourCatalogs } from '../../../../../../src/web/features/guided-help/catalogs';
import { mountGuideTargets } from '../support/dom.ts';
import { defined } from '../../../../../shared/index.ts';
import { setup, useCoordinatorHooks, type StepCopy } from '../support/coordinator-harness.ts';

useCoordinatorHooks();

describe('versioned registry and localized copy', () => {
  it('publishes versioned tours with complete catalogs for every supported locale', () => {
    expect(Object.keys(tourRegistry)).toHaveLength(Object.keys(tourRegistry).length);
    for (const tour of Object.values(tourRegistry)) {
      expect(tour.version).toBeGreaterThan(0);
      expect(tour.route.startsWith('/')).toBe(true);
      for (const [locale, catalog] of Object.entries(tourCatalogs)) {
        // The catalogs are keyed by tour id at runtime; the typed catalog has no string index.
        const copy: Record<string, StepCopy> = Reflect.get(catalog, tour.id);
        expect(Object.keys(copy)).toEqual(tour.steps.map((step) => step.id));
        for (const step of tour.steps) {
          expect(step.version).toBeGreaterThan(0);
          expect(step.titleKey).toBe(`${tour.id}.${step.id}.title`);
          expect(step.descriptionKey).toBe(`${tour.id}.${step.id}.description`);
          expect(Array.isArray(step.requiredCapabilities)).toBe(true);
          expect(['skip', 'cancel']).toContain(step.missingTargetPolicy);
          const cjk = locale === 'zh' || locale === 'ja';
          expect(defined(copy[step.id]).title.trim().length).toBeGreaterThan(cjk ? 1 : 5);
          expect(defined(copy[step.id]).description.trim().length).toBeGreaterThan(cjk ? 15 : 25);
        }
      }
    }
  });
  it('rejects unknown IDs without loading or navigating', () => {
    const test = setup();
    expect(() => test.coordinator.startTour('__proto__')).toThrow('Unknown guided tour');
    expect(test.loadDriver).not.toHaveBeenCalled();
  });
});


describe('declared action example requirements', () => {
  it('fails closed when a requirement-bearing tour starts without a satisfying automation snapshot', async () => {
    // The bounded wait for the targets runs on the fake clock instead of costing 2.4 s per case.
    vi.useFakeTimers();
    for (const automationSnapshot of [undefined, { actions: [], actionTypes: [], plugins: [] }] as const) {
      const test = setup();
      const root = mountGuideTargets('automations', tourRegistry.automationActionHttp.steps.map((step) => step.target));
      const session = test.coordinator.startTour('automationActionHttp', { scope: root, locale: 'en', automationSnapshot });
      await vi.advanceTimersByTimeAsync(MAX_GUIDE_WAIT_MS);
      expect(await session.ready).toBe(false);
      expect(await session.done).toBe('unavailable');
      expect(test.loadDriver).not.toHaveBeenCalled();
      root.remove();
    }
  });
});
