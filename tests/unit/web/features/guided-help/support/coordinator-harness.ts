import { afterEach, beforeEach, vi } from 'vitest';
import type { Config, DriveStep, Driver } from '../../../../../../src/web/features/guided-help/model/tour-driver.ts';
import { createTourCoordinator } from '../../../../../../src/web/features/guided-help/model/coordinator.ts';
import { rectList } from '../../../../support/dom.ts';
import { removeGuideFixtures } from './dom.ts';

/** The title and description a tour catalog holds for one step. */
export interface StepCopy {
  title: string;
  description: string;
}

/** A fake shared tour engine: records calls and lets a test press the popover buttons (`next`, `close`, `done`). */
export function driverFixture() {
  let config: Config = {};
  let steps: DriveStep[] = [];
  let index = 0;
  // Driver steps may name their element by selector or factory; the fixtures always pass the element itself.
  const elementOf = (step: DriveStep | undefined): Element | undefined => {
    const element = step?.element;
    if (element instanceof Element) return element;
    if (typeof element === 'function') return element();
    return undefined;
  };
  const invoke = (hook: Config['onHighlighted']) =>
    hook?.(elementOf(steps[index]), steps[index] ?? {}, { driver: engine, config, state: {}, index });
  const drive = vi.fn((next = 0) => {
    index = next;
    invoke(config.onHighlighted);
  });
  const engine: Driver = {
    isActive: () => false,
    refresh: () => {},
    drive,
    setConfig: vi.fn((next: Config) => { config = next; }),
    setSteps: vi.fn((next: DriveStep[]) => { steps = next; }),
    getConfig: () => config,
    getState: () => undefined,
    getActiveIndex: () => index,
    isFirstStep: () => index === 0,
    isLastStep: () => index === steps.length - 1,
    getActiveStep: () => steps[index],
    getActiveElement: () => elementOf(steps[index]),
    getPreviousElement: () => undefined,
    getPreviousStep: () => steps[index - 1],
    getNextStep: () => steps[index + 1],
    moveNext: vi.fn(() => {
      index++;
      invoke(config.onHighlighted);
    }),
    movePrevious: vi.fn(() => {
      index--;
      invoke(config.onHighlighted);
    }),
    moveTo: () => {},
    hasNextStep: () => index < steps.length - 1,
    hasPreviousStep: () => index > 0,
    highlight: () => {},
    updatePopover: () => {},
    advance: () => {},
    nudge: () => {},
    destroy: vi.fn(() => invoke(config.onDestroyed)),
  };
  const driver = vi.fn((next: Config) => {
    config = next;
    return engine;
  });
  const loadDriver = vi.fn(async () => ({ driver }));
  return {
    driver,
    drive,
    engine,
    loadDriver,
    config: () => config,
    steps: () => steps,
    next: () => invoke(config.onNextClick),
    close: () => invoke(config.onCloseClick),
    done: () => invoke(config.onDoneClick),
  };
}

const owned: Array<ReturnType<typeof createTourCoordinator>> = [];

/** Registers a coordinator a test built itself, so it is disposed after the test like the ones `setup` makes. */
export function own(coordinator: ReturnType<typeof createTourCoordinator>): ReturnType<typeof createTourCoordinator> {
  owned.push(coordinator);
  return coordinator;
}

/** A coordinator wired to a fake driver and to session storage; it is disposed after the test. */
export function setup() {
  const fixture = driverFixture();
  const coordinator = createTourCoordinator({ loadDriver: fixture.loadDriver, storage: () => sessionStorage });
  owned.push(coordinator);
  return { ...fixture, coordinator };
}

/** Registers the per-test hooks every coordinator spec needs: clean storage, fake layout, and disposal. */
export function useCoordinatorHooks(): void {
  beforeEach(() => {
    sessionStorage.clear();
    // Happy DOM has no layout engine; production visibility always uses real browser geometry.
    vi.spyOn(HTMLElement.prototype, 'getClientRects').mockImplementation(function (this: HTMLElement) {
      return this.isConnected ? rectList(new DOMRect(0, 0, 120, 30)) : rectList();
    });
  });
  afterEach(() => {
    for (const coordinator of owned.splice(0)) coordinator.dispose();
    removeGuideFixtures();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });
}
