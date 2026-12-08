import {
  ACTIVE_CLASSES, BODY_CLASSES, BUTTON_CLASSES, HOLE_CLASSES, OVERLAY_CLASSES,
  POP_CLASSES, PRIMARY_BUTTON_CLASSES, PROGRESS_CLASSES, ROW_CLASSES, TITLE_CLASSES,
  ensureTourStyles,
} from './styles.ts';
import {
  blocksManualAdvance, completionEvents, completionMatches, editableTarget,
  effectiveCompletion, performAction, resolveTarget, visibleTarget, waitDelay,
} from './dom.ts';
import type {
  TourAlign, TourDirection, TourHandle,
  TourOptions, TourPlacement, TourStep, TourStepContext,
} from './types.ts';

let tourIds = 0;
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
