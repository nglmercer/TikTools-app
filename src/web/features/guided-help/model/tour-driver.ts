import { startTour, type TourAlign, type TourOptions, type TourPlacement, type TourStep } from '@tiktools/plugin-ui/tour';

/** Element reference accepted by the shared tour driver. */
export type DriveElement = string | Element | (() => Element | undefined) | undefined;

export interface DriveStep {
  element?: DriveElement;
  data?: Record<string, unknown>;
  popover?: {
    title?: string;
    description?: string;
    progressText?: string;
    side?: 'top' | 'right' | 'bottom' | 'left';
    align?: 'start' | 'center' | 'end';
  };
}

export interface DriverHookContext {
  driver: Driver;
  config: Config;
  state: unknown;
  index: number;
}

type DriverHook = (element: Element | undefined, step: DriveStep, context: DriverHookContext) => void;

/** Small driver facade consumed by the guide coordinator. The shape mirrors
 * the parts of the driver facade the coordinator uses, but the implementation is the
 * shared dependency-free engine from `@tiktools/plugin-ui/tour`. */
export interface Config {
  animate?: boolean;
  smoothScroll?: boolean;
  allowClose?: boolean;
  allowKeyboardControl?: boolean;
  popoverClass?: string;
  allowedElements?: Element[];
  nextBtnText?: string;
  prevBtnText?: string;
  doneBtnText?: string;
  closeBtnLabel?: string;
  progressText?: string;
  showProgress?: boolean;
  showButtons?: Array<'next' | 'previous' | 'close'>;
  onHighlighted?: DriverHook;
  onNextClick?: DriverHook;
  onDoneClick?: DriverHook;
  onPrevClick?: DriverHook;
  onCloseClick?: DriverHook;
  onDestroyed?: DriverHook;
  onElementMissing?: () => boolean | void;
}

export interface Driver {
  isActive(): boolean;
  refresh(): void;
  drive(stepIndex?: number): void;
  setConfig(config: Config): void;
  setSteps(steps: DriveStep[]): void;
  getConfig(): Config;
  getState(): unknown;
  getActiveIndex(): number;
  isFirstStep(): boolean;
  isLastStep(): boolean;
  getActiveStep(): DriveStep | undefined;
  getActiveElement(): Element | undefined;
  getPreviousElement(): Element | undefined;
  getPreviousStep(): DriveStep | undefined;
  getNextStep(): DriveStep | undefined;
  moveNext(): void;
  movePrevious(): void;
  moveTo(index: number): void;
  hasNextStep(): boolean;
  hasPreviousStep(): boolean;
  highlight(step: DriveStep): void;
  updatePopover(): void;
  advance(): void;
  nudge(): void;
  destroy(): void;
}

function resolveElement(reference: DriveElement): Element | undefined {
  if (typeof reference === 'string') return document.querySelector(reference) ?? undefined;
  if (typeof reference === 'function') return reference() ?? undefined;
  return reference;
}

function placementOf(step: DriveStep | undefined): TourPlacement {
  return step?.popover?.side ?? 'auto';
}

function alignOf(step: DriveStep | undefined): TourAlign {
  return step?.popover?.align ?? 'center';
}

/** Creates a driver-compatible facade over the shared tour engine. */
export function createTourDriver(initialConfig: Config = {}): Driver {
  let config: Config = { ...initialConfig };
  let steps: DriveStep[] = [];
  let engine: ReturnType<typeof startTour> | undefined;
  let destroyed = false;
  let activeIndex = 0;
  const labels = {
    next: config.nextBtnText ?? 'Next',
    back: config.prevBtnText ?? 'Back',
    done: config.doneBtnText ?? 'Done',
    skip: config.closeBtnLabel ?? 'Close',
  };
  const options: TourOptions = {
    controlled: true,
    injectStyles: false,
    autoStart: false,
    progress: config.showProgress !== false,
    keyboard: config.allowKeyboardControl !== false,
    closeOnOverlayClick: config.allowClose !== false,
    popoverClass: config.popoverClass,
    animated: config.animate !== false,
    smoothScroll: config.smoothScroll !== false,
    onNextClick: () => invoke(config.onNextClick),
    onBackClick: () => invoke(config.onPrevClick),
    onDoneClick: () => invoke(config.onDoneClick),
    onCloseClick: () => invoke(config.onCloseClick),
    onFinish: () => invoke(config.onDestroyed),
    onTargetMissing: () => config.onElementMissing?.() === false ? false : undefined,
    onStep: (nextIndex) => {
      activeIndex = nextIndex;
      invoke(config.onHighlighted, nextIndex);
    },
  };
  const pluginSteps: TourStep[] = [];

  function syncControls(): void {
    labels.next = config.nextBtnText ?? 'Next';
    labels.back = config.prevBtnText ?? 'Back';
    labels.done = config.doneBtnText ?? 'Done';
    labels.skip = config.closeBtnLabel ?? 'Close';
    const buttons = config.showButtons ?? ['next', 'previous', 'close'];
    options.showNext = buttons.includes('next');
    options.showBack = buttons.includes('previous');
    options.showClose = buttons.includes('close');
    options.closeText = config.closeBtnLabel ?? 'Close';
    options.progress = config.showProgress !== false;
    options.keyboard = config.allowKeyboardControl !== false;
    options.closeOnOverlayClick = config.allowClose !== false;
    options.popoverClass = config.popoverClass;
    options.animated = config.animate !== false;
    options.smoothScroll = config.smoothScroll !== false;
    options.formatProgress = config.progressText
      ? (current, total) => (config.progressText ?? '').replace('{{current}}', String(current + 1)).replace('{{total}}', String(total))
      : undefined;
  }

  function convert(step: DriveStep): TourStep {
    return {
      selector: () => resolveElement(step.element) ?? null,
      title: step.popover?.title ?? '',
      body: step.popover?.description ?? '',
      titleHtml: step.popover?.title,
      bodyHtml: step.popover?.description,
      progressText: step.popover?.progressText,
      placement: placementOf(step),
      align: alignOf(step),
      onMissing: 'stop',
      focus: 'popover',
    };
  }

  function syncSteps(): void {
    pluginSteps.splice(0, pluginSteps.length, ...steps.map(convert));
  }

  function ensureEngine(): ReturnType<typeof startTour> {
    syncControls();
    if (!engine) {
      syncSteps();
      engine = startTour(pluginSteps, labels, options);
    }
    return engine;
  }

  function hookContext(index = activeIndex): DriverHookContext {
    return { driver: api, config, state: {}, index };
  }

  function invoke(hook: DriverHook | undefined, index = activeIndex): void {
    const step = steps[index] ?? {};
    hook?.(resolveElement(step.element), step, hookContext(index));
  }

  function moveTo(index: number): void {
    if (destroyed || index < 0 || index >= steps.length) return;
    activeIndex = index;
    ensureEngine().moveTo(index);
  }

  const api: Driver = {
    isActive: () => !destroyed && engine?.active() === true,
    refresh: () => engine?.refresh(),
    drive: (stepIndex = 0) => moveTo(stepIndex),
    setConfig: (next: Config) => {
      config = { ...config, ...next };
      syncControls();
    },
    setSteps: (next: DriveStep[]) => {
      steps = [...next];
      if (engine) syncSteps();
    },
    getConfig: () => config,
    getState: () => undefined,
    getActiveIndex: () => activeIndex,
    isFirstStep: () => activeIndex === 0,
    isLastStep: () => activeIndex === steps.length - 1,
    getActiveStep: () => steps[activeIndex],
    getActiveElement: () => engine?.element() ?? undefined,
    getPreviousElement: () => resolveElement(steps[activeIndex - 1]?.element),
    getPreviousStep: () => steps[activeIndex - 1],
    getNextStep: () => steps[activeIndex + 1],
    moveNext: () => moveTo(activeIndex + 1),
    movePrevious: () => moveTo(activeIndex - 1),
    moveTo,
    hasNextStep: () => activeIndex < steps.length - 1,
    hasPreviousStep: () => activeIndex > 0,
    highlight: (step: DriveStep) => {
      steps = [step];
      syncSteps();
      moveTo(0);
    },
    updatePopover: () => engine?.refresh(),
    advance: () => moveTo(activeIndex + 1),
    nudge: () => moveTo(activeIndex + 1),
    destroy: () => {
      if (destroyed) return;
      destroyed = true;
      engine?.stop();
      if (!engine) invoke(config.onDestroyed);
    },
  };
  syncControls();
  return api;
}
