import { afterEach, expect, test, vi } from 'vitest';

import { createTourDriver } from '../../../../../../src/web/features/guided-help/model/tour-driver.ts';
import { defined } from '../../../../../shared/index.ts';
import { expectElement } from '../../../../support/dom.ts';
import { rectList } from '../../../../support/dom.ts';

function popover(): HTMLElement {
  return expectElement(document.body, '.ui-tour-popover', HTMLElement);
}

function button(selector: string): HTMLButtonElement {
  return expectElement(popover(), selector, HTMLButtonElement);
}

function mockLayout(): void {
  vi.spyOn(HTMLElement.prototype, 'getClientRects').mockImplementation(function (this: HTMLElement) {
    return this.isConnected ? rectList(new DOMRect(0, 0, 120, 30)) : rectList();
  });
}

afterEach(() => {
  document.head.innerHTML = '';
  document.body.innerHTML = '';
  vi.restoreAllMocks();
});

test('renders through the shared engine without injecting plugin utility styles', async () => {
  // Arrange: two visible targets and driver-style step data with escaped catalog copy.
  mockLayout();
  document.body.innerHTML = '<button id="first">First target</button><button id="second">Second target</button>';
  const first = expectElement(document.body, '#first', HTMLButtonElement);
  const highlighted: string[] = [];
  const driver = createTourDriver({
    nextBtnText: 'Next',
    prevBtnText: 'Back',
    doneBtnText: 'Done',
    closeBtnLabel: 'Close guide',
    popoverClass: 'tiktools-guide',
    showProgress: true,
    showButtons: ['next', 'previous', 'close'],
    onHighlighted: (_element, step) => {
      highlighted.push(String(step.data?.id ?? ''));
    },
  });

  // Act: set the full plan and highlight the first step.
  driver.setSteps([
    {
      element: first,
      data: { id: 'first' },
      popover: {
        title: '&lt;First&gt;',
        description: '&lt;safe&gt;',
        progressText: '1 of 2',
      },
    },
    {
      element: '#second',
      data: { id: 'second' },
      popover: { title: 'Second', description: 'Second body', progressText: '2 of 2' },
    },
  ]);
  driver.drive(0);

  // Assert: escaped copy renders as text, progress is explicit, and the host owns styling.
  await vi.waitFor(() => expect(popover().textContent).toContain('<First>'));
  expect(popover().textContent).toContain('<safe>');
  expect(popover().textContent).toContain('1 of 2');
  expect(first.classList.contains('ui-tour-active-element')).toBe(true);
  expect(document.head.querySelector('style')).toBeNull();
  expect(highlighted).toEqual(['first']);
  driver.destroy();
});

test('controlled navigation delegates decisions to the host callbacks', async () => {
  // Arrange: the callback, not the engine, decides when the second step appears.
  mockLayout();
  document.body.innerHTML = '<button id="first">First target</button><button id="second">Second target</button>';
  const driver = createTourDriver({
    nextBtnText: 'Next',
    prevBtnText: 'Back',
    doneBtnText: 'Done',
    progressText: '{{current}} of {{total}}',
    showProgress: true,
    showButtons: ['next', 'previous', 'close'],
    onNextClick: (_element, _step, context) => {
      context.driver.moveNext();
    },
  });
  driver.setSteps([
    { element: '#first', popover: { title: 'First', description: 'First body' } },
    { element: '#second', popover: { title: 'Second', description: 'Second body' } },
  ]);
  driver.drive(0);
  await vi.waitFor(() => expect(popover().textContent).toContain('First'));
  expect(popover().textContent).toContain('1 of 2');

  // Act: press the engine button. The callback performs the actual movement.
  button('.ui-tour-next').click();

  // Assert: the second target is highlighted and the active class moves with it.
  await vi.waitFor(() => expect(popover().textContent).toContain('Second'));
  const first = expectElement(document.body, '#first', HTMLButtonElement);
  const second = expectElement(document.body, '#second', HTMLButtonElement);
  expect(first.classList.contains('ui-tour-active-element')).toBe(false);
  expect(second.classList.contains('ui-tour-active-element')).toBe(true);
  expect(driver.getActiveIndex()).toBe(1);
  driver.destroy();
});

test('the close control delegates dismissal and destroy removes the overlay', async () => {
  // Arrange: close only reports the user's intent, matching the coordinator ownership model.
  mockLayout();
  document.body.innerHTML = '<button id="target">Target</button>';
  const closes: number[] = [];
  const driver = createTourDriver({
    closeBtnLabel: 'Close guide',
    showButtons: ['close'],
    onCloseClick: () => {
      closes.push(1);
    },
  });
  driver.setSteps([{ element: '#target', popover: { title: 'Only', description: 'Only body' } }]);
  driver.drive(0);
  await vi.waitFor(() => expect(popover().textContent).toContain('Only'));

  // Act: press close, then let the host destroy the session.
  button('.ui-tour-close').click();

  // Assert: the callback owns the outcome and destruction removes every artifact.
  expect(closes).toHaveLength(1);
  expect(document.querySelector('.ui-tour-overlay')).not.toBeNull();
  driver.destroy();
  expect(document.querySelector('.ui-tour-overlay')).toBeNull();
  expect(defined(document.body.querySelector('#target')).classList.contains('ui-tour-active-element')).toBe(false);
});
