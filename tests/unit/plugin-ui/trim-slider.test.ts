import { expect, test } from 'vitest';
import { mount } from '@vue/test-utils';

import TrimSlider from '../../../packages/plugin-ui/src/vue/TrimSlider.vue';
import { defined } from '../../shared/index.ts';

function rangeInput(wrapper: ReturnType<typeof mount>, index: number, name: string) {
  const inputs = wrapper.findAll<HTMLInputElement>('input[type="range"]');
  return defined(inputs[index], name);
}

test('moving the start shortens the emitted duration at the end of a 30s source', async () => {
  // Arrange: a selection that already reaches the end of the source.
  const wrapper = mount(TrimSlider, { props: { start: 0, duration: 30, max: 30 } });
  const start = rangeInput(wrapper, 0, 'trim start input');

  // Act: the user moves the start into the file.
  start.element.value = '10';
  await start.trigger('input');

  // Assert: the clip is honestly 20s, not a clipped 30s request.
  expect(wrapper.emitted('update:start')).toEqual([[10]]);
  expect(wrapper.emitted('update:duration')).toEqual([[20]]);
});

test('moving the end caps the selection at the backend 30s reference limit', async () => {
  // Arrange: a long source allows dragging beyond the reference cap.
  const wrapper = mount(TrimSlider, { props: { start: 10, duration: 30, max: 80 } });
  const end = rangeInput(wrapper, 1, 'trim end input');

  // Act: the user drags the end beyond start + 30s.
  end.element.value = '55';
  await end.trigger('input');

  // Assert: the emitted selection ends exactly at 40s.
  expect(wrapper.emitted('update:duration')).toEqual([[30]]);
});

test('range input keeps tenth-of-a-second precision', async () => {
  // Arrange: precision matters for removing silence without losing speech.
  const wrapper = mount(TrimSlider, { props: { start: 0, duration: 30, max: 60 } });
  const end = rangeInput(wrapper, 1, 'trim end input');

  // Act: the user selects a fractional end.
  end.element.value = '12.34';
  await end.trigger('input');

  // Assert: the emitted duration uses the slider's 0.1s step.
  expect(wrapper.emitted('update:duration')).toEqual([[12.3]]);
});
