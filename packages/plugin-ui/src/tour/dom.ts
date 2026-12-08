import type { TourCompletion, TourDemoAction, TourStep, TourTarget } from './types.ts';

export function isTextControl(element: Element): element is HTMLInputElement | HTMLTextAreaElement {
  return element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement;
}

export function editableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return isTextControl(target) || target instanceof HTMLSelectElement || target.isContentEditable;
}

export function setNativeValue(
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

export function dispatchInputAndChange(element: Element): void {
  element.dispatchEvent(new Event('input', { bubbles: true }));
  element.dispatchEvent(new Event('change', { bubbles: true }));
}

export function performAction(element: Element, action: TourDemoAction): void {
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

export function completionEvents(completion: TourCompletion): string[] {
  if (completion.type === 'click') return ['click'];
  if (completion.type === 'input') return ['input'];
  return ['change'];
}

export function completionMatches(element: Element, completion: TourCompletion): boolean {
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

export function effectiveCompletion(step: TourStep): TourCompletion | null {
  if (step.completion) return step.completion;
  if (step.interactive === true) return { type: 'click' };
  return null;
}

export function blocksManualAdvance(step: TourStep): boolean {
  return effectiveCompletion(step) !== null || step.advanceWhen !== undefined;
}

export function resolveTarget(target: TourTarget): Element | null {
  if (typeof target === 'string') return document.querySelector(target);
  return target();
}

export function visibleTarget(element: Element): boolean {
  if (element.closest('[hidden]')) return false;
  if (element instanceof HTMLElement && typeof element.checkVisibility === 'function') {
    return element.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true });
  }
  return true;
}

export function waitDelay(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 40));
}
