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
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.fixed{position:fixed;}');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.box-border{box-sizing:border-box;}');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.hover\\:bg-\\[\\#3b82f6\\]:hover');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.disabled\\:opacity-50:disabled');
  expect(PLUGIN_UI_UTILITY_CSS).toContain('.text-\\[length\\:11px\\]{font-size:11px;}');

  const overlays = document.body.querySelectorAll('.fixed.inset-0');
  expect(overlays).toHaveLength(2);
  first.stop();
  second.stop();
});
