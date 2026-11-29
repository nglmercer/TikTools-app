import { DOMWrapper } from '@vue/test-utils';
import { nextTick } from 'vue';
import { defined } from '../../shared/index.ts';
import { expectElement } from './dom.ts';

/** Anything that exposes the DOM it renders: a `VueWrapper` or a `DOMWrapper`. */
interface HasElement { element: Element }

/** The control a `BaseFormRow` labels: the label is found by its leading text, the control by the label's `for`. */
export function fieldByLabel(root: HasElement, text: string): DOMWrapper<HTMLElement> {
  const labels = [...root.element.querySelectorAll('label')];
  const label = defined(labels.find((item) => item.textContent?.trim().startsWith(text)), `a label starting with "${text}"`);
  return new DOMWrapper(expectElement(root.element, `[id="${label.htmlFor}"]`, HTMLElement));
}

/** Labels of the options a `BaseComboBox` offers once its trigger is clicked (the listbox is teleported to the body). */
export async function comboOptionLabels(trigger: Pick<DOMWrapper<Element>, 'trigger'>): Promise<string[]> {
  await trigger.trigger('click');
  await nextTick();
  return [...document.body.querySelectorAll('[role="option"]')].map((option) => option.textContent?.trim() ?? '');
}

/** Opens a `BaseComboBox` through its trigger and chooses the option with this label. */
export async function pickOption(trigger: Pick<DOMWrapper<Element>, 'trigger'>, label: string): Promise<void> {
  await trigger.trigger('click');
  await nextTick();
  const options = [...document.body.querySelectorAll<HTMLElement>('[role="option"]')];
  defined(options.find((option) => option.textContent?.trim() === label), `an option labelled "${label}"`).click();
  await nextTick();
}

/** Types a number into a `BaseSpinBox` and leaves the field, which is when the spin box commits the value. */
export async function setNumber(input: Pick<DOMWrapper<Element>, 'setValue' | 'trigger'>, value: number): Promise<void> {
  await input.setValue(String(value));
  await input.trigger('blur');
}
