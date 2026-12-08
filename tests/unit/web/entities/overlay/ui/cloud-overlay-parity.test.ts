import { enableAutoUnmount, mount } from '@vue/test-utils';
import { afterEach, expect, test } from 'vitest';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import OverlayCanvas from '../../../../../../src/widgets/runtime/render/OverlayCanvas.vue';
import { compileCloudV1Document } from '../../../../../../src/widgets/runtime/compile-cloud-v1.ts';
import { addElement, emptyOverlay, readOverlayDocument, updateElement, type OverlayDocument, type OverlayElement } from '../../../../../../src/shared/cloud-overlay-schema.ts';
import CloudOverlayPreview from '../../../../../../src/web/entities/overlay/ui/CloudOverlayPreview.vue';
import { defined } from '../../../../../shared/index.ts';

enableAutoUnmount(afterEach);

function layoutDocument(): OverlayDocument {
  let document = addElement(emptyOverlay('gift', 'Parity'), 'text');
  document = addElement(document, 'avatar');
  document = updateElement(document, 'text-1', { x: 480, y: 270, width: 960, height: 540, opacity: 0.5 });
  document = updateElement(document, 'avatar-1', { x: 1440, y: 0, width: 192, height: 108 });
  return document;
}

function boxStyles(wrapper: ReturnType<typeof mount>, selector: string): string[] {
  return wrapper.findAll<HTMLElement>(selector).map((box) => {
    const style = box.element.style;
    return [style.left, style.top, style.width, style.height, style.opacity].join('|');
  });
}

test('one valid document gets the same geometry in the editor preview and the OBS widget', () => {
  const document = layoutDocument();
  expect(readOverlayDocument(document)).not.toBeNull();
  const compiled = defined(compileCloudV1Document(document));
  const preview = mountWithPlugins(CloudOverlayPreview, { props: { document } });
  const widget = mount(OverlayCanvas, { props: { document: compiled, item: null, stickyValues: {} } });

  const fromPreview = boxStyles(preview, '.cloud-overlay-preview__box');
  expect(fromPreview).toEqual(['25%|25%|50%|50%|0.5', '75%|0%|10%|10%|1']);
  expect(boxStyles(widget, '.overlay-canvas-box')).toEqual(fromPreview);
  expect(preview.get<HTMLElement>('.cloud-overlay-preview').element.style.aspectRatio)
    .toBe(widget.get<HTMLElement>('.overlay-canvas').element.style.aspectRatio);
});

test('a widget element renders its compiled design inside the canvas', () => {
  const document = addElement(emptyOverlay('gift', 'Widget'), 'widget');
  const compiled = defined(compileCloudV1Document(document));
  const widget = mount(OverlayCanvas, { props: { document: compiled, item: null, stickyValues: { 'viewer.name': 'Ada' } } });
  // The embedded widget design renders as a card, not as a second canvas.
  expect(widget.findAll('.overlay-item-card')).toHaveLength(1);
  expect(widget.text()).toContain('Ada');
});

test('the editor preview draws a widget element as its card', () => {
  const document = addElement(emptyOverlay('gift', 'Widget'), 'widget');
  const preview = mountWithPlugins(CloudOverlayPreview, { props: { document } });
  expect(preview.findAll('.overlay-item-card')).toHaveLength(1);
});

test('presentation stays renderer specific while the geometry is shared', () => {
  const document = addElement(emptyOverlay('chat', 'Presentation'), 'text');
  const field: OverlayDocument = {
    ...document,
    elements: document.elements.map((element): OverlayElement => (
      element.type === 'text' ? { ...element, source: { kind: 'field', field: 'chat.message' } } : element
    )),
  };
  const compiled = defined(compileCloudV1Document(field));
  const preview = mountWithPlugins(CloudOverlayPreview, { props: { document: field } });
  const widget = mount(OverlayCanvas, { props: { document: compiled, item: null, stickyValues: { 'chat.message': 'hello' } } });
  expect(preview.text()).toBe('{chat.message}');
  expect(widget.text()).toBe('hello');
});

test('the OBS runtime renders nothing for a document that fails compilation', () => {
  expect(compileCloudV1Document(null)).toBeNull();
  expect(compileCloudV1Document({ overlayVersion: 1, elements: 'broken' })).toBeNull();
});
