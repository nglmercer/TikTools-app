import { afterEach, expect, test, vi } from 'vitest';
import { mount, type VueWrapper } from '@vue/test-utils';
import { defineComponent, ref } from 'vue';

import TrimSlider from '@tiktools/plugin-ui/vue/TrimSlider.vue';
import { defined } from '../../shared/index.ts';

function harness(initialStart: number, initialDuration: number) {
  return defineComponent({
    components: { TrimSlider },
    props: { max: { type: Number, default: 30 } },
    setup() {
      const start = ref(initialStart);
      const duration = ref(initialDuration);
      return { start, duration };
    },
    template: '<TrimSlider v-model:start="start" v-model:duration="duration" :max="max" />',
  });
}

function thumb(wrapper: VueWrapper, index: number, name: string) {
  const thumbs = wrapper.findAll<HTMLButtonElement>('.tk-trim__thumb');
  return defined(thumbs[index], name);
}

function label(wrapper: VueWrapper, index: number, name: string) {
  const labels = wrapper.findAll('.tk-trim__labels span');
  return defined(labels[index], name);
}

function mockTrackWidth(width: number): void {
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, width, 24));
}

const POINTER_ID = 1;

function movePointer(clientX: number): void {
  window.dispatchEvent(new PointerEvent('pointermove', { clientX, pointerId: POINTER_ID }));
  window.dispatchEvent(new PointerEvent('pointerup', { clientX, pointerId: POINTER_ID }));
}

afterEach(() => {
  vi.restoreAllMocks();
});

test('dragging the start shortens the duration at the end of a 30s source', async () => {
  // Arrange: the selection initially covers the complete 30s source.
  mockTrackWidth(100);
  const wrapper = mount(harness(0, 30), { props: { max: 30 } });
  const track = wrapper.get('.tk-trim__track');

  // Act: the user drags the nearest thumb to the 10s position.
  await track.trigger('pointerdown', { button: 0, pointerId: POINTER_ID, clientX: 100 / 3 });
  movePointer(100 / 3);
  await wrapper.vm.$nextTick();

  // Assert: the clip is honestly 20s, not a clipped 30s request.
  expect(label(wrapper, 0, 'start label').text()).toBe('10.0s');
  expect(label(wrapper, 1, 'duration label').text()).toBe('20.0s');
  expect(label(wrapper, 2, 'end label').text()).toBe('30.0s');
});

test('dragging the end caps the selection at the backend 30s reference limit', async () => {
  // Arrange: a long source allows dragging beyond the reference cap.
  mockTrackWidth(100);
  const wrapper = mount(harness(10, 20), { props: { max: 80 } });
  const track = wrapper.get('.tk-trim__track');

  // Act: the user drags near the end of the long timeline.
  await track.trigger('pointerdown', { button: 0, pointerId: POINTER_ID, clientX: 95 });
  movePointer(95);
  await wrapper.vm.$nextTick();

  // Assert: the emitted selection ends exactly at start + 30s.
  expect(label(wrapper, 0, 'start label').text()).toBe('10.0s');
  expect(label(wrapper, 1, 'duration label').text()).toBe('30.0s');
  expect(label(wrapper, 2, 'end label').text()).toBe('40.0s');
});

test('dragging a thumb keeps tenth-of-a-second precision', async () => {
  // Arrange: precision matters for removing silence without losing speech.
  mockTrackWidth(100);
  const wrapper = mount(harness(0, 30), { props: { max: 60 } });
  const end = thumb(wrapper, 1, 'trim end thumb');
  Object.defineProperty(end.element, 'getBoundingClientRect', { value: () => new DOMRect(42, 0, 16, 16) });

  // Act: the user grabs the end thumb 6px off center and drags it to 12.3s.
  await end.trigger('pointerdown', { button: 0, pointerId: POINTER_ID, clientX: 56 });
  movePointer(26.5);
  await wrapper.vm.$nextTick();

  // Assert: the selection uses the slider's 0.1s step.
  expect(label(wrapper, 0, 'start label').text()).toBe('0.0s');
  expect(label(wrapper, 1, 'duration label').text()).toBe('12.3s');
  expect(label(wrapper, 2, 'end label').text()).toBe('12.3s');
});
