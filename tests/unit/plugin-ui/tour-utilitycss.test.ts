import { afterEach, expect, test } from 'vitest';

import { startTour } from '../../../packages/plugin-ui/src/tour.ts';
import { PLUGIN_UI_UTILITY_CSS } from '../../../packages/plugin-ui/src/utility.generated.ts';
import { expectElement } from '../support/dom.ts';

const labels = { next: 'Next', back: 'Back', done: 'Done', skip: 'Skip' };

afterEach(() => {
  document.head.innerHTML = '';
  document.body.innerHTML = '';
});

test('injects the generated utility stylesheet once for sandboxed tours', () => {
  // Arrange: a real target exists, but assertions run before the measurement frames.
  document.body.innerHTML = '<button id="target" type="button">Target</button>';

  // Act: two tours overlap; both must share the same generated style element.
  const first = startTour([{ selector: '#target', title: 'Title', body: 'Body' }], labels);
  const second = startTour([{ selector: '#target', title: 'Title', body: 'Body' }], labels);

  // Assert: the iframe gets exactly one self-contained utility stylesheet.
  const styles = document.head.querySelectorAll('#tiktools-plugin-ui-utilitycss');
  expect(styles).toHaveLength(1);
  const style = expectElement(document.head, '#tiktools-plugin-ui-utilitycss', HTMLStyleElement);
  expect(style.textContent).toContain(PLUGIN_UI_UTILITY_CSS);
  expect(PLUGIN_UI_UTILITY_CSS).toContain('--tk-accent:#6366f1');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.ui-tour-overlay');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.ui-tour-popover');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.ui-plugin-button-primary');

  const overlays = document.body.querySelectorAll('.ui-tour-overlay');
  expect(overlays).toHaveLength(2);
  first.stop();
  second.stop();
});
