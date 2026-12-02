/** Minimal interactive guide engine for the plugin UI: a spotlight hole over
 * the target element plus a popover card. Dependency-free (driver.js cannot
 * reach into this sandboxed frame from the host, so the tour lives inside the
 * page). Static hint text moves here: read once, interactively, then gone. */
export interface TourStep {
  selector: string;
  title: string;
  body: string;
  /** Runs before measuring the target: switch tabs, open sections. */
  prepare?: () => void;
  /** Interactive step: the target stays clickable and clicking it advances
   * the tour (no Next button). The overlay stops intercepting pointer events. */
  interactive?: boolean;
  /** Poll-based advance: the step waits until this returns true (checked
   * every 250 ms), e.g. the engine reporting ready. No Next button either. */
  advanceWhen?: () => boolean;
}

export interface TourHandle {
  stop(): void;
  active(): boolean;
}

export function startTour(steps: TourStep[], labels: { next: string; back: string; done: string; skip: string }): TourHandle {
  let index = 0;
  let closed = false;
  const overlay = document.createElement('div');
  overlay.className = 'tour-overlay';
  const hole = document.createElement('div');
  hole.className = 'tour-hole';
  const pop = document.createElement('div');
  pop.className = 'tour-pop';
  pop.setAttribute('role', 'dialog');
  overlay.append(hole, pop);

  function target(step: TourStep): Element | null {
    return document.querySelector(step.selector);
  }

  let poller: ReturnType<typeof setInterval> | undefined;
  let clickTarget: Element | null = null;
  let clickListener: (() => void) | null = null;
  function clearPoller() {
    if (poller !== undefined) clearInterval(poller);
    poller = undefined;
  }
  function clearClickTarget() {
    if (clickTarget && clickListener) clickTarget.removeEventListener('click', clickListener, true);
    clickTarget = null;
    clickListener = null;
  }

  function place(retries = 2) {
    clearPoller();
    clearClickTarget();
    const step = steps[index];
    if (!step) { stop(); return; }
    step.prepare?.();
    // prepare() typically switches tabs or expands sections: the target does
    // not exist until Vue re-renders, so measuring happens after two frames
    // (one for the state change, one for the layout settle).
    requestAnimationFrame(() => {
      if (closed) return;
      requestAnimationFrame(() => {
        if (closed) return;
        const el = target(step);
        if (!el) {
          if (retries > 0) { place(retries - 1); return; }
          index += 1;
          place();
          return;
        }
        render(el, step);
      });
    });
  }

  function render(el: Element, step: TourStep) {
    if (closed) return;
    el.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    const rect = el.getBoundingClientRect();
    const pad = 6;
    hole.style.top = `${rect.top - pad}px`;
    hole.style.left = `${rect.left - pad}px`;
    hole.style.width = `${rect.width + pad * 2}px`;
    hole.style.height = `${rect.height + pad * 2}px`;
    pop.innerHTML = '';
    const h = document.createElement('strong');
    h.textContent = step.title;
    const p = document.createElement('p');
    p.textContent = step.body;
    const row = document.createElement('div');
    row.className = 'tour-pop__row';
    const skip = document.createElement('button');
    skip.type = 'button';
    skip.className = 'tour-pop__skip';
    skip.textContent = labels.skip;
    skip.onclick = () => stop();
    // Interactive/waiting steps advance through the action itself, so the
    // overlay must let pointer events reach the target.
    const handsOff = step.interactive === true || step.advanceWhen !== undefined;
    overlay.style.pointerEvents = handsOff ? 'none' : 'auto';
    pop.style.pointerEvents = 'auto';
    const back = document.createElement('button');
    back.type = 'button';
    back.textContent = labels.back;
    back.disabled = index === 0;
    back.onclick = () => { index -= 1; place(); };
    row.append(skip, back);
    if (!handsOff) {
      const next = document.createElement('button');
      next.type = 'button';
      next.className = 'primary';
      next.textContent = index === steps.length - 1 ? labels.done : labels.next;
      next.onclick = () => { index += 1; place(); };
      row.append(next);
    } else {
      const forward = () => { index += 1; place(); };
      if (step.interactive === true) {
        clickTarget = el;
        clickListener = () => forward();
        // Capture: the control's own handler must still run (it starts the
        // download, opens the picker, ...) — the tour only observes.
        el.addEventListener('click', clickListener, true);
      }
      if (step.advanceWhen !== undefined) {
        poller = setInterval(() => {
          if (step.advanceWhen?.() === true) {
            clearPoller();
            forward();
          }
        }, 250);
      }
    }
    pop.append(h, p, row);
    const top = rect.bottom + 10;
    const fitsBelow = top + 140 < window.innerHeight;
    pop.style.top = `${fitsBelow ? top : Math.max(8, rect.top - 150)}px`;
    pop.style.left = `${Math.max(8, Math.min(rect.left, window.innerWidth - 300))}px`;
  }

  function stop() {
    if (closed) return;
    closed = true;
    clearPoller();
    clearClickTarget();
    overlay.remove();
    window.removeEventListener('resize', relayout);
  }

  overlay.addEventListener('click', (event) => {
    if (event.target === overlay) stop();
  });
  const relayout = () => place();
  window.addEventListener('resize', relayout);
  document.body.append(overlay);
  place();
  return { stop, active: () => !closed };
}
