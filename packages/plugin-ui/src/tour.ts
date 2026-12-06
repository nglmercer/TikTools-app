import { ensurePluginUiUtilityStyles } from './styles.ts';

/** Dependency-free interactive guide engine for plugin webviews. It supports
 * asynchronous SPA transitions, hash redirects, modal targets, keyboard control,
 * interactive form steps and automatic input/select demonstrations while staying
 * inside the sandboxed document: the host application cannot cross that
 * boundary. */

const OVERLAY_CLASSES = 'ui-tour-overlay';
const HOLE_CLASSES = 'ui-tour-hole';
const POP_CLASSES = 'ui-tour-popover';
const ACTIVE_CLASSES = 'ui-tour-active-element';
const PROGRESS_CLASSES = 'ui-tour-progress';
const TITLE_CLASSES = 'ui-tour-title';
const BODY_CLASSES = 'ui-tour-body';
const ROW_CLASSES = 'ui-tour-row';
const BUTTON_CLASSES = 'ui-tour-button';
const PRIMARY_BUTTON_CLASSES =
  `${BUTTON_CLASSES} ui-tour-button-primary`;

let tourIds = 0;

function ensureTourStyles(): void {
  ensurePluginUiUtilityStyles();
}

export type TourDirection = 'forward' | 'backward';
export type TourTarget = string | (() => Element | null);
export type TourPlacement = 'auto' | 'top' | 'bottom' | 'left' | 'right';
export type TourAlign = 'start' | 'center' | 'end';

export interface TourStepContext {
  direction: TourDirection;
  index: number;
  step: TourStep;
}

/** Automatic demonstration performed after the step is visible. Events are
 * dispatched so Vue/vanilla listeners observe the same input as a user action. */
export type TourDemoAction =
  | { type: 'focus' }
  | { type: 'click' }
  | { type: 'input'; value: string; append?: boolean }
  | { type: 'select'; value: string }
  | { type: 'check'; checked: boolean };

/** User action required before advancing. When `value`/`checked` is omitted,
 * the first matching input/change/click event advances the tour. */
export type TourCompletion =
  | { type: 'click' }
  | { type: 'input'; value?: string }
  | { type: 'select'; value?: string }
  | { type: 'check'; checked?: boolean };

export interface TourStep {
  selector: TourTarget;
  title: string;
  body: string;
  /** Hash route or redirect applied before `prepare`. Hash routes preserve the
   * live tour; full-page redirects reload the document, so the host application
   * must restart/resume the tour after that navigation. */
  navigate?: string | ((context: TourStepContext) => void | Promise<void>);
  /** Runs after `navigate` and before measuring the target. Use it to select
   * tabs, open modals or close editor state. It runs for forward and backward
   * movement, so implementations should be idempotent. */
  prepare?: (context: TourStepContext) => void | Promise<void>;
  /** Extra readiness condition beyond the target existing. Strings are treated
   * as selectors; functions are polled until true. */
  waitFor?: string | (() => boolean);
  /** Maximum wait for async route/tab/modal rendering. Defaults to 2000 ms. */
  timeoutMs?: number;
  /** What to do when the target never appears. Defaults to `skip`. */
  onMissing?: 'skip' | 'stop';
  /** Preferred popover side. `auto` tries bottom, top, right and left. */
  placement?: TourPlacement;
  /** Alignment along the chosen side. Defaults to `center`. */
  align?: TourAlign;
  /** Preformatted progress label for externally controlled guides. */
  progressText?: string;
  /** Trusted HTML used by the host after it has escaped user/catalog copy.
   * Plain `title`/`body` remain text-only; plugin callers should not pass these fields. */
  titleHtml?: string;
  bodyHtml?: string;
  /** Focus behavior after rendering. Defaults to `target` for interactive form
   * steps and `popover` otherwise. */
  focus?: 'target' | 'popover' | 'none';
  /** Automatic demonstration of a click/input/select/check action. */
  perform?: TourDemoAction;
  /** Delay before `perform`, useful so the user can see the highlighted control. */
  performDelayMs?: number;
  /** User action required to advance; the overlay lets pointer events through. */
  completion?: TourCompletion;
  /** Backward-compatible click-to-advance shorthand for `completion: click`. */
  interactive?: boolean;
  /** Poll-based custom advance predicate, checked every 100 ms. */
  advanceWhen?: () => boolean;
}

export interface TourOptions {
  /** ArrowLeft/ArrowRight and Escape keyboard control. Defaults to true. */
  keyboard?: boolean;
  /** Clicking the dimmed overlay ends the guide. Defaults to true. */
  closeOnOverlayClick?: boolean;
  /** Default target wait in milliseconds. Defaults to 2000. */
  defaultTimeoutMs?: number;
  /** Default demonstration delay in milliseconds. Defaults to 150. */
  performDelayMs?: number;
  /** Show a step counter. Defaults to true. */
  progress?: boolean;
  /** Custom progress formatter. */
  formatProgress?: (index: number, total: number) => string;
  /** Called after a target is rendered. */
  onStep?: (index: number, step: TourStep) => void;
  /** Called exactly once: true when the final Done/Next completes the tour. */
  onFinish?: (completed: boolean) => void;
  /** Called for prepare/navigation/runtime errors. Without it errors are logged. */
  onError?: (error: unknown) => void;
  /** Called after a target misses its deadline. Return false when the caller
   * owns recovery; otherwise the step's `onMissing` policy applies. */
  onTargetMissing?: (step: TourStep, index: number) => boolean | void;
  /** Inject the plugin UI utility stylesheet. Host documents compile the same
   * recipes into their own stylesheet and pass false. Defaults to true. */
  injectStyles?: boolean;
  /** Start on step zero immediately. Externally controlled guides pass false
   * and choose the first step with `moveTo`. Defaults to true. */
  autoStart?: boolean;
  /** Let the caller own navigation. Popover controls invoke the callbacks
   * below instead of moving directly. */
  controlled?: boolean;
  /** Show a close button in the popover header. */
  showClose?: boolean;
  /** Accessible label and tooltip for the close button. */
  closeText?: string;
  /** Show/hide footer navigation controls. Both default to true. */
  showNext?: boolean;
  showBack?: boolean;
  /** Additional classes for the popover element. */
  popoverClass?: string;
  /** Animate overlay movement. Defaults to true. */
  animated?: boolean;
  /** Smoothly scroll targets into view. Defaults to true. */
  smoothScroll?: boolean;
  onNextClick?: () => void;
  onBackClick?: () => void;
  onDoneClick?: () => void;
  onCloseClick?: () => void;
}

export interface TourHandle {
  stop(): void;
  active(): boolean;
  current(): number;
  next(): void;
  back(): void;
  /** Resolves true when the last step completes, false when skipped/stopped. */
  finished: Promise<boolean>;
  /** Jump directly to a zero-based step index in externally controlled guides. */
  moveTo(index: number): void;
  /** Re-measure the active target and reposition the overlay. */
  refresh(): void;
  /** Current highlighted element, if a step is rendered. */
  element(): Element | null;
}

function isTextControl(element: Element): element is HTMLInputElement | HTMLTextAreaElement {
  return element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement;
}

function editableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return isTextControl(target) || target instanceof HTMLSelectElement || target.isContentEditable;
}

function setNativeValue(
  control: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement,
  value: string,
): void {
  const prototype = control instanceof HTMLTextAreaElement
    ? HTMLTextAreaElement.prototype
    : control instanceof HTMLSelectElement
      ? HTMLSelectElement.prototype
      : HTMLInputElement.prototype;
  const descriptor = Object.getOwnPropertyDescriptor(prototype, 'value');
  if (descriptor?.set) descriptor.set.call(control, value);
  else control.value = value;
}

function dispatchInputAndChange(element: Element): void {
  element.dispatchEvent(new Event('input', { bubbles: true }));
  element.dispatchEvent(new Event('change', { bubbles: true }));
}

function performAction(element: Element, action: TourDemoAction): void {
  if (!(element instanceof HTMLElement)) return;
  if (action.type === 'focus') {
    element.focus({ preventScroll: true });
    return;
  }
  if (action.type === 'click') {
    element.click();
    return;
  }
  if (action.type === 'input' && isTextControl(element)) {
    const value = action.append === true ? `${element.value}${action.value}` : action.value;
    setNativeValue(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
    return;
  }
  if (action.type === 'select' && element instanceof HTMLSelectElement) {
    setNativeValue(element, action.value);
    dispatchInputAndChange(element);
    return;
  }
  if (action.type === 'check' && element instanceof HTMLInputElement) {
    element.checked = action.checked;
    dispatchInputAndChange(element);
  }
}

function completionEvents(completion: TourCompletion): string[] {
  if (completion.type === 'click') return ['click'];
  if (completion.type === 'input') return ['input'];
  return ['change'];
}

function completionMatches(element: Element, completion: TourCompletion): boolean {
  if (completion.type === 'click') return true;
  if (completion.type === 'input' && isTextControl(element)) {
    return completion.value === undefined || element.value === completion.value;
  }
  if (completion.type === 'select' && element instanceof HTMLSelectElement) {
    return completion.value === undefined || element.value === completion.value;
  }
  if (completion.type === 'check' && element instanceof HTMLInputElement) {
    return completion.checked === undefined || element.checked === completion.checked;
  }
  return false;
}

function effectiveCompletion(step: TourStep): TourCompletion | null {
  if (step.completion) return step.completion;
  if (step.interactive === true) return { type: 'click' };
  return null;
}

function blocksManualAdvance(step: TourStep): boolean {
  return effectiveCompletion(step) !== null || step.advanceWhen !== undefined;
}

function resolveTarget(target: TourTarget): Element | null {
  if (typeof target === 'string') return document.querySelector(target);
  return target();
}

function visibleTarget(element: Element): boolean {
  if (element.closest('[hidden]')) return false;
  if (element instanceof HTMLElement && typeof element.checkVisibility === 'function') {
    return element.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true });
  }
  return true;
}

function waitDelay(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 40));
}

export function startTour(
  steps: TourStep[],
  labels: { next: string; back: string; done: string; skip: string },
  options: TourOptions = {},
): TourHandle {
  const tourId = ++tourIds;
  let index = 0;
  let closed = false;
  let moving = false;
  let interactionAdvanced = false;
  let token = 0;
  let poller: ReturnType<typeof setInterval> | undefined;
  let performTimer: ReturnType<typeof setTimeout> | undefined;
  let resizeObserver: ResizeObserver | null = null;
  let currentElement: Element | null = null;
  let currentStep: TourStep | null = null;
  const listeners: Array<{ element: Element; type: string; listener: EventListener }> = [];

  if (options.injectStyles !== false) ensureTourStyles();
  const overlay = document.createElement('div');
  overlay.className = OVERLAY_CLASSES;
  overlay.style.margin = '0';
  overlay.style.padding = '0';
  overlay.style.border = '0';
  overlay.style.background = 'transparent';
  overlay.style.overflow = 'visible';
  overlay.style.maxWidth = 'none';
  overlay.style.maxHeight = 'none';
  overlay.style.width = '100vw';
  overlay.style.visibility = 'hidden';
  overlay.style.height = '100vh';
  const hole = document.createElement('div');
  hole.className = HOLE_CLASSES;
  if (options.animated === false) hole.style.transition = 'none';
  hole.setAttribute('aria-hidden', 'true');
  const pop = document.createElement('div');
  pop.className = `${POP_CLASSES}${options.popoverClass ? ` ${options.popoverClass}` : ''}`;
  pop.setAttribute('role', 'dialog');
  pop.setAttribute('aria-live', 'polite');
  overlay.append(hole, pop);
  document.body.append(overlay);

  function syncOverlayHost(element: Element): void {
    // Modal dialogs make every element outside their own DOM subtree inert,
    // even when that element is promoted to the top layer. Hosting the overlay
    // inside the active dialog is therefore required for real pointer events.
    const dialog = element.closest('dialog[open]');
    const host = dialog ?? document.body;
    if (overlay.parentElement !== host) host.append(overlay);
  }

  function removeListenerRegistrations(): void {
    for (const registration of listeners.splice(0)) {
      registration.element.removeEventListener(registration.type, registration.listener, true);
    }
  }

  function clearStepArtifacts(): void {
    if (poller !== undefined) clearInterval(poller);
    poller = undefined;
    if (performTimer !== undefined) clearTimeout(performTimer);
    performTimer = undefined;
    resizeObserver?.disconnect();
    resizeObserver = null;
    removeListenerRegistrations();
    currentElement?.classList.remove(ACTIVE_CLASSES);
    interactionAdvanced = false;
  }

  async function applyNavigate(step: TourStep, context: TourStepContext): Promise<void> {
    if (typeof step.navigate === 'function') {
      await step.navigate(context);
      return;
    }
    if (typeof step.navigate !== 'string') return;
    if (step.navigate.startsWith('#')) {
      if (window.location.hash !== step.navigate) window.location.hash = step.navigate;
      return;
    }
    window.location.assign(step.navigate);
  }

  function additionalWaitReady(step: TourStep): boolean {
    if (step.waitFor === undefined) return true;
    if (typeof step.waitFor === 'string') return document.querySelector(step.waitFor) !== null;
    return step.waitFor();
  }

  async function waitForTarget(step: TourStep, version: number): Promise<Element | null> {
    const timeout = step.timeoutMs ?? options.defaultTimeoutMs ?? 2000;
    const started = Date.now();
    while (!closed && token === version) {
      const element = resolveTarget(step.selector);
      if (element && visibleTarget(element) && additionalWaitReady(step)) return element;
      if (Date.now() - started >= timeout) return null;
      await waitDelay();
    }
    return null;
  }

  function missingStepDirection(direction: TourDirection): void {
    index += direction === 'backward' ? -1 : 1;
  }

  async function showStep(direction: TourDirection): Promise<void> {
    const version = ++token;
    clearStepArtifacts();
    currentElement = null;
    currentStep = null;

    while (!closed && token === version) {
      const step = steps[index];
      if (!step) {
        close(true);
        return;
      }
      const context: TourStepContext = { direction, index, step };
      try {
        await applyNavigate(step, context);
        if (closed || token !== version) return;
        await step.prepare?.(context);
        if (closed || token !== version) return;
        const element = await waitForTarget(step, version);
        if (closed || token !== version) return;
        if (element) {
          render(element, step);
          return;
        }
      } catch (error) {
        fail(error);
        return;
      }

      if (options.onTargetMissing?.(step, index) === false) return;
      if (step.onMissing === 'stop') {
        close(false);
        return;
      }
      missingStepDirection(direction);
      if (index < 0) {
        close(false);
        return;
      }
    }
  }

  function listen(element: Element, type: string, listener: EventListener): void {
    element.addEventListener(type, listener, true);
    listeners.push({ element, type, listener });
  }

  function forwardFromInteraction(): void {
    if (interactionAdvanced || closed) return;
    interactionAdvanced = true;
    go(1);
  }

  function setupCompletion(element: Element, step: TourStep): void {
    const completion = effectiveCompletion(step);
    if (completion) {
      const listener = () => {
        if (completionMatches(element, completion)) forwardFromInteraction();
      };
      for (const type of completionEvents(completion)) listen(element, type, listener);
    }
    if (step.advanceWhen !== undefined) {
      poller = setInterval(() => {
        if (step.advanceWhen?.() === true) {
          if (poller !== undefined) clearInterval(poller);
          poller = undefined;
          forwardFromInteraction();
        }
      }, 100);
    }
  }

  function focusTarget(element: Element, step: TourStep): void {
    const mode = step.focus ?? (effectiveCompletion(step) ? 'target' : 'popover');
    if (mode === 'none') return;
    if (mode === 'target' && element instanceof HTMLElement) {
      element.focus({ preventScroll: true });
      return;
    }
    if (mode === 'popover') {
      pop.tabIndex = -1;
      pop.focus({ preventScroll: true });
    }
  }

  function render(element: Element, step: TourStep): void {
    if (closed) return;
    currentElement?.classList.remove(ACTIVE_CLASSES);
    currentElement = element;
    currentStep = step;
    element.classList.add(ACTIVE_CLASSES);
    syncOverlayHost(element);
    overlay.style.visibility = 'visible';
    element.scrollIntoView({ block: 'nearest', behavior: options.smoothScroll === false ? 'auto' : 'smooth' });

    pop.innerHTML = '';
    const titleId = `tiktools-tour-title-${tourId}-${index}`;
    if (options.showClose === true) {
      const closeButton = document.createElement('button');
      closeButton.type = 'button';
      closeButton.className = 'ui-tour-close';
      closeButton.textContent = '×';
      closeButton.setAttribute('aria-label', options.closeText ?? labels.skip);
      closeButton.title = options.closeText ?? labels.skip;
      closeButton.onclick = () => requestClose();
      pop.append(closeButton);
    }
    const progressText = step.progressText ?? options.formatProgress?.(index, steps.length) ?? `${index + 1} / ${steps.length}`;
    if (options.progress !== false && progressText) {
      const progress = document.createElement('span');
      progress.className = PROGRESS_CLASSES;
      progress.textContent = progressText;
      pop.append(progress);
    }
    const title = document.createElement('strong');
    title.id = titleId;
    title.className = TITLE_CLASSES;
    if (step.titleHtml !== undefined) title.innerHTML = step.titleHtml;
    else title.textContent = step.title;
    const body = document.createElement('div');
    body.className = BODY_CLASSES;
    if (step.bodyHtml !== undefined) body.innerHTML = step.bodyHtml;
    else body.textContent = step.body;
    pop.setAttribute('aria-labelledby', titleId);

    const row = document.createElement('div');
    row.className = ROW_CLASSES;
    const skip = document.createElement('button');
    skip.type = 'button';
    skip.className = BUTTON_CLASSES;
    skip.textContent = labels.skip;
    skip.onclick = () => stop();
    const back = document.createElement('button');
    back.type = 'button';
    back.className = `${BUTTON_CLASSES} ui-tour-back`;
    back.textContent = labels.back;
    back.disabled = index === 0;
    back.onclick = () => backward();
    if (!options.controlled) row.append(skip);
    if (options.showBack !== false) row.append(back);

    const handsOff = blocksManualAdvance(step);
    overlay.style.pointerEvents = handsOff ? 'none' : 'auto';
    pop.style.pointerEvents = 'auto';
    if (!handsOff && options.showNext !== false) {
      const next = document.createElement('button');
      next.type = 'button';
      next.className = `${PRIMARY_BUTTON_CLASSES} ui-tour-next`;
      next.textContent = index === steps.length - 1 ? labels.done : labels.next;
      next.onclick = () => forward();
      row.append(next);
    }

    pop.append(title, body, row);
    setupCompletion(element, step);
    if (step.perform) {
      performTimer = setTimeout(() => {
        if (!closed && currentElement === element && step.perform) performAction(element, step.perform);
      }, step.performDelayMs ?? options.performDelayMs ?? 150);
    }
    if (typeof ResizeObserver !== 'undefined') {
      resizeObserver = new ResizeObserver(() => layout());
      resizeObserver.observe(element);
    }
    layout();
    focusTarget(element, step);
    options.onStep?.(index, step);
  }

  function popoverCoordinates(
    placement: Exclude<TourPlacement, 'auto'>,
    rect: DOMRect,
    width: number,
    height: number,
    align: TourAlign,
  ): { left: number; top: number } {
    const horizontal = align === 'start' ? rect.left : align === 'end' ? rect.right - width : rect.left + rect.width / 2 - width / 2;
    const vertical = align === 'start' ? rect.top : align === 'end' ? rect.bottom - height : rect.top + rect.height / 2 - height / 2;
    if (placement === 'top') return { left: horizontal, top: rect.top - height - 10 };
    if (placement === 'left') return { left: rect.left - width - 10, top: vertical };
    if (placement === 'right') return { left: rect.right + 10, top: vertical };
    return { left: horizontal, top: rect.bottom + 10 };
  }

  function clampPopoverPosition(
    left: number,
    top: number,
    width: number,
    height: number,
  ): { left: number; top: number } {
    const maxLeft = Math.max(8, window.innerWidth - width - 8);
    const maxTop = Math.max(8, window.innerHeight - height - 8);
    return {
      left: Math.min(Math.max(8, left), maxLeft),
      top: Math.min(Math.max(8, top), maxTop),
    };
  }

  function targetOverlapArea(
    position: { left: number; top: number },
    rect: DOMRect,
    width: number,
    height: number,
  ): number {
    const horizontal = Math.max(
      0,
      Math.min(position.left + width, rect.right) - Math.max(position.left, rect.left),
    );
    const vertical = Math.max(
      0,
      Math.min(position.top + height, rect.bottom) - Math.max(position.top, rect.top),
    );
    return horizontal * vertical;
  }

  function layout(): void {
    if (closed || !currentElement || !currentStep) return;
    const rect = currentElement.getBoundingClientRect();
    const pad = 6;
    hole.style.top = `${rect.top - pad}px`;
    hole.style.left = `${rect.left - pad}px`;
    hole.style.width = `${rect.width + pad * 2}px`;
    hole.style.height = `${rect.height + pad * 2}px`;

    const width = Math.min(304, Math.max(120, window.innerWidth - 16));
    pop.style.width = `${width}px`;
    const measured = pop.getBoundingClientRect();
    const height = measured.height || 140;
    const preferred = currentStep.placement ?? 'auto';
    const placements: Array<Exclude<TourPlacement, 'auto'>> = preferred === 'auto'
      ? ['bottom', 'top', 'right', 'left']
      : [preferred];
    let best: { left: number; top: number; overlap: number } | null = null;
    for (const placement of placements) {
      const raw = popoverCoordinates(placement, rect, width, height, currentStep.align ?? 'center');
      const coordinates = clampPopoverPosition(raw.left, raw.top, width, height);
      const overlap = targetOverlapArea(coordinates, rect, width, height);
      if (overlap === 0) {
        best = { ...coordinates, overlap };
        break;
      }
      if (!best || overlap < best.overlap) best = { ...coordinates, overlap };
    }
    const coordinates = best ?? clampPopoverPosition(0, rect.bottom + 10, width, height);
    pop.style.left = `${coordinates.left}px`;
    pop.style.top = `${coordinates.top}px`;
  }

  function forward(): void {
    if (!options.controlled) {
      go(1);
      return;
    }
    if (index === steps.length - 1) (options.onDoneClick ?? options.onNextClick)?.();
    else options.onNextClick?.();
  }

  function backward(): void {
    if (!options.controlled) {
      go(-1);
      return;
    }
    options.onBackClick?.();
  }

  function requestClose(): void {
    if (!options.controlled) {
      stop();
      return;
    }
    if (options.onCloseClick) options.onCloseClick();
    else stop();
  }

  function moveTo(nextIndex: number): void {
    if (moving || closed || nextIndex < 0 || nextIndex >= steps.length) return;
    const direction: TourDirection = nextIndex < index ? 'backward' : 'forward';
    moving = true;
    index = nextIndex;
    void showStep(direction).finally(() => {
      moving = false;
    });
  }

  function go(delta: number): void {
    if (moving || closed) return;
    if (delta < 0 && index === 0) return;
    moving = true;
    index += delta;
    void showStep(delta < 0 ? 'backward' : 'forward').finally(() => {
      moving = false;
    });
  }

  function keyboard(event: KeyboardEvent): void {
    if (closed) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      requestClose();
      return;
    }
    if (options.keyboard === false || editableTarget(event.target)) return;
    if (event.key === 'ArrowLeft') {
      event.preventDefault();
      backward();
    }
    if (event.key === 'ArrowRight' && (!currentStep || !blocksManualAdvance(currentStep))) {
      event.preventDefault();
      forward();
    }
  }

  let settleFinished: (completed: boolean) => void = () => {};
  let settled = false;
  const finished = new Promise<boolean>((resolve) => {
    settleFinished = resolve;
  });
  function settle(completed: boolean): void {
    if (settled) return;
    settled = true;
    settleFinished(completed);
    options.onFinish?.(completed);
  }

  function cleanup(): void {
    clearStepArtifacts();
    currentElement = null;
    currentStep = null;
    token += 1;
    window.removeEventListener('resize', layout);
    window.removeEventListener('scroll', layout, true);
    window.removeEventListener('keydown', keyboard, true);
    overlay.remove();
  }

  function close(completed: boolean): void {
    if (closed) return;
    closed = true;
    cleanup();
    settle(completed);
  }

  function fail(error: unknown): void {
    if (options.onError) options.onError(error);
    else console.error(error);
    close(false);
  }

  function stop(): void {
    close(false);
  }

  overlay.addEventListener('click', (event) => {
    if (options.closeOnOverlayClick !== false && event.target === overlay) requestClose();
  });
  window.addEventListener('resize', layout);
  window.addEventListener('scroll', layout, true);
  window.addEventListener('keydown', keyboard, true);

  if (options.autoStart !== false) {
    moving = true;
    void showStep('forward').finally(() => {
      moving = false;
    });
  }

  return {
    stop,
    active: () => !closed,
    current: () => index,
    next: forward,
    back: backward,
    finished,
    moveTo,
    refresh: layout,
    element: () => currentElement,
  };
}
