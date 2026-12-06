import { afterEach, expect, test, vi } from 'vitest';

import { startTour, type TourStep } from '../../../packages/plugin-ui/src/tour.ts';
import { defined } from '../../shared/index.ts';
import { expectElement, toElement } from '../support/dom.ts';

const labels = { next: 'Next', back: 'Back', done: 'Done', skip: 'Skip' };

function popover(): HTMLElement {
  const dialogs = [...document.querySelectorAll('[role="dialog"]')];
  return toElement(defined(dialogs.at(-1), 'tour popover'), HTMLElement);
}

function popoverButton(text: string): HTMLButtonElement {
  const buttons = [...popover().querySelectorAll('button')];
  return defined(buttons.find((button) => button.textContent === text), `${text} button`);
}

function clickPopoverButton(text: string): void {
  popoverButton(text).click();
}

afterEach(() => {
  document.head.innerHTML = '';
  document.body.innerHTML = '';
  window.location.hash = '';
});

test('waits for an asynchronous tab target without rerunning prepare on relayout', async () => {
  // Arrange: the target appears only after the tab render tick.
  document.body.innerHTML = `
    <button id="tab" type="button">Tab</button>
    <section id="panel" style="display: none"><div id="target">Target</div></section>
  `;
  const panel = expectElement(document.body, '#panel', HTMLElement);
  let prepares = 0;
  const step: TourStep = {
    selector: '#target',
    title: 'Async tab',
    body: 'Waits for the tab panel.',
    prepare: () => {
      prepares += 1;
      setTimeout(() => {
        panel.style.display = 'block';
      }, 0);
    },
    timeoutMs: 500,
  };

  // Act: start the guide and force a relayout after it renders.
  const tour = startTour([step], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Async tab'));
  window.dispatchEvent(new Event('resize'));
  await Promise.resolve();

  // Assert: measurement retried the target, while resize only repositioned it.
  expect(prepares).toBe(1);
  expect(popover().textContent).toContain('1 / 1');
  tour.stop();
});


test('lets a controlled caller recover when a target misses its deadline', async () => {
  // Arrange: the target is absent long enough to miss its short deadline.
  document.body.innerHTML = '<button id="late-target" type="button" hidden>Late</button>';
  const missing: number[] = [];
  const tour = startTour([
    {
      selector: '#late-target',
      title: 'Late target',
      body: 'The caller decides how to recover.',
      timeoutMs: 5,
    },
  ], labels, {
    onTargetMissing: (_step, index) => {
      missing.push(index);
      return false;
    },
  });

  // Assert: the engine stays alive but invisible while the caller owns recovery.
  await vi.waitFor(() => expect(missing).toEqual([0]));
  expect(tour.active()).toBe(true);
  expect(document.querySelector('.ui-tour-overlay')).not.toBeNull();

  // Act: reveal the target and restart the same step, as an external coordinator would.
  const target = expectElement(document.body, '#late-target', HTMLButtonElement);
  target.hidden = false;
  tour.moveTo(0);

  // Assert: the same tour can still render instead of having closed as a failure.
  await vi.waitFor(() => expect(popover().textContent).toContain('Late target'));
  tour.stop();
});

test('hash redirection and prepare run again in reverse for backward navigation', async () => {
  // Arrange: two hash-routed tab panels with idempotent tab activation.
  document.body.innerHTML = `
    <button id="general-target" type="button">General</button>
    <button id="advanced-target" type="button">Advanced</button>
  `;
  const directions: string[] = [];
  const steps: TourStep[] = [
    {
      selector: '#general-target',
      title: 'General',
      body: 'General tab.',
      navigate: '#general',
      prepare: ({ direction }) => {
        directions.push(direction);
      },
    },
    {
      selector: '#advanced-target',
      title: 'Advanced',
      body: 'Advanced tab.',
      navigate: '#advanced',
      prepare: ({ direction }) => {
        directions.push(direction);
      },
    },
  ];

  // Act: move forward into the advanced route and back into the general route.
  const tour = startTour(steps, labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('General'));
  clickPopoverButton('Next');
  await vi.waitFor(() => expect(popover().textContent).toContain('Advanced'));
  clickPopoverButton('Back');
  await vi.waitFor(() => expect(popover().textContent).toContain('General'));

  // Assert: hash navigation is idempotent and backward preparation is explicit.
  expect(window.location.hash).toBe('#general');
  expect(directions).toEqual(['forward', 'forward', 'backward']);
  tour.stop();
});

test('requires the exact input value before advancing', async () => {
  // Arrange: the first step is completed by typing Ada, not by pressing Next.
  document.body.innerHTML = '<input id="name" aria-label="Name" />';
  const input = expectElement(document.body, '#name', HTMLInputElement);
  const tour = startTour([
    {
      selector: '#name',
      title: 'Type a name',
      body: 'Type Ada exactly.',
      completion: { type: 'input', value: 'Ada' },
    },
    { selector: '#name', title: 'Name complete', body: 'The input matched.' },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Type a name'));

  // Act: enter a wrong value, then the expected one.
  input.value = 'Grace';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await Promise.resolve();
  expect(popover().textContent).toContain('Type a name');
  input.value = 'Ada';
  input.dispatchEvent(new Event('input', { bubbles: true }));

  // Assert: only the exact completion advances to the second step.
  await vi.waitFor(() => expect(popover().textContent).toContain('Name complete'));
  expect(tour.current()).toBe(1);
  tour.stop();
});

test('requires a select choice and demonstrates form input with real events', async () => {
  // Arrange: a user-driven select step followed by an automatic input demonstration.
  document.body.innerHTML = `
    <select id="mode" aria-label="Mode"><option value="safe">Safe</option><option value="fast">Fast</option></select>
    <input id="server" aria-label="Server" />
  `;
  const select = expectElement(document.body, '#mode', HTMLSelectElement);
  const input = expectElement(document.body, '#server', HTMLInputElement);
  const seen: string[] = [];
  input.addEventListener('input', () => {
    seen.push(input.value);
  });
  const tour = startTour([
    {
      selector: '#mode',
      title: 'Choose fast',
      body: 'Choose the fast mode.',
      completion: { type: 'select', value: 'fast' },
    },
    {
      selector: '#server',
      title: 'Server example',
      body: 'The guide fills the field as a demonstration.',
      perform: { type: 'input', value: 'http://127.0.0.1:8080' },
      performDelayMs: 0,
    },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Choose fast'));

  // Act: choose the wrong value, then the required one.
  select.value = 'safe';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  await Promise.resolve();
  expect(popover().textContent).toContain('Choose fast');
  select.value = 'fast';
  select.dispatchEvent(new Event('change', { bubbles: true }));

  // Assert: the tour advances and the automatic input action dispatches input events.
  await vi.waitFor(() => expect(popover().textContent).toContain('Server example'));
  await vi.waitFor(() => expect(seen).toContain('http://127.0.0.1:8080'));
  expect(input.value).toBe('http://127.0.0.1:8080');
  tour.stop();
});

test('uses the modal as overlay host so guide controls stay interactive', async () => {
  // Arrange: a native open dialog owns the target.
  document.body.innerHTML = `
    <dialog open><input id="modal-input" aria-label="Modal input" /></dialog>
  `;
  const dialog = expectElement(document.body, 'dialog', HTMLDialogElement);
  const tour = startTour([
    { selector: '#modal-input', title: 'Modal field', body: 'This target is inside a modal.' },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Modal field'));

  // Assert: the guide lives inside the dialog because elements outside a modal
  // dialog are inert to real pointer events even when visually promoted.
  const overlay = expectElement(document.body, '.ui-tour-overlay', HTMLElement);
  expect(overlay.parentElement).toBe(dialog);
  tour.stop();
});

test('click completion lets the target handler open the modal before waiting for its field', async () => {
  // Arrange: the click listener advances in capture phase before the app opens the dialog.
  document.body.innerHTML = `
    <button id="open" type="button">Open</button>
    <dialog id="modal"><input id="token" aria-label="Token" /></dialog>
    <button id="close" type="button">Close</button>
  `;
  const dialog = expectElement(document.body, '#modal', HTMLDialogElement);
  const open = expectElement(document.body, '#open', HTMLButtonElement);
  const close = expectElement(document.body, '#close', HTMLButtonElement);
  dialog.remove();
  open.addEventListener('click', () => {
    document.body.append(dialog);
    dialog.setAttribute('open', '');
  });
  close.addEventListener('click', () => {
    dialog.remove();
  });
  dialog.append(close);

  const tour = startTour([
    {
      selector: '#open',
      title: 'Open settings',
      body: 'Open the modal.',
      completion: { type: 'click' },
    },
    {
      selector: '#token',
      title: 'Token',
      body: 'The field is already inside the open modal.',
      prepare: () => {
        if (!dialog.isConnected) document.body.append(dialog);
        dialog.setAttribute('open', '');
      },
    },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Open settings'));

  // Act: the user performs the requested click.
  open.click();

  // Assert: the engine observes the click first, then waits for the modal field.
  await vi.waitFor(() => expect(popover().textContent).toContain('Token'));
  tour.stop();
});

test('skips a missing optional target and finishes with Done', async () => {
  // Arrange: the first target never appears, while the second exists.
  document.body.innerHTML = '<button id="final" type="button">Final</button>';
  const finished: boolean[] = [];
  const tour = startTour([
    {
      selector: '#missing',
      title: 'Missing',
      body: 'This optional target is absent.',
      timeoutMs: 20,
    },
    { selector: '#final', title: 'Final', body: 'The existing target.' },
  ], labels, {
    onFinish: (completed) => {
      finished.push(completed);
    },
  });

  // Act: wait for the missing step to be skipped, then finish the tour.
  await vi.waitFor(() => expect(popover().textContent).toContain('Final'), { timeout: 1000 });
  expect(tour.current()).toBe(1);
  clickPopoverButton('Done');

  // Assert: completion is reported exactly once.
  await expect(tour.finished).resolves.toBe(true);
  expect(finished).toEqual([true]);
  expect(document.querySelector('.ui-tour-overlay')).toBeNull();
});

test('keyboard arrows move non-interactive steps without stealing input editing keys', async () => {
  // Arrange: the same input is safe to highlight while editing.
  document.body.innerHTML = '<input id="field" aria-label="Field" />';
  const input = expectElement(document.body, '#field', HTMLInputElement);
  const tour = startTour([
    { selector: '#field', title: 'First', body: 'First step.' },
    { selector: '#field', title: 'Second', body: 'Second step.' },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('First'));

  // Act: use the global forward key, then the same key while the input is focused.
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' }));
  await vi.waitFor(() => expect(popover().textContent).toContain('Second'));
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  await new Promise((resolve) => setTimeout(resolve, 60));

  // Assert: input editing wins, while ArrowLeft and Escape still control the guide.
  expect(popover().textContent).toContain('Second');
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft' }));
  await vi.waitFor(() => expect(popover().textContent).toContain('First'));
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
  expect(tour.active()).toBe(false);
});

test('clamps small-viewport placement without covering an interactive target', async () => {
  // Arrange: bottom fits nowhere, while top fits only after horizontal clamping.
  vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(260);
  vi.spyOn(window, 'innerHeight', 'get').mockReturnValue(320);
  document.body.innerHTML = '<button id="close" type="button">Close modal</button>';
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function rectangle(this: HTMLElement) {
    if (this.id === 'close') return new DOMRect(180, 210, 60, 30);
    if (this.getAttribute('role') === 'dialog') return new DOMRect(0, 0, 244, 184);
    return new DOMRect(0, 0, 0, 0);
  });

  // Act: render a click-completion step in the constrained webview.
  const tour = startTour([
    {
      selector: '#close',
      title: 'Close',
      body: 'The popover must not cover this button.',
      completion: { type: 'click' },
    },
  ], labels);
  await vi.waitFor(() => expect(popover().textContent).toContain('Close'));

  // Assert: the clamped top position remains inside the viewport and above the target.
  const left = Number.parseFloat(popover().style.left);
  const top = Number.parseFloat(popover().style.top);
  expect(left).toBe(8);
  expect(top).toBe(16);
  expect(top + 184).toBeLessThanOrEqual(210);
  tour.stop();
});
