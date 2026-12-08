import { enableAutoUnmount, mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import EditorWorkspace from '../../../../../../src/web/shared/ui/editor/EditorWorkspace.vue';
import { defined } from '../../../../../shared/index.ts';

enableAutoUnmount(afterEach);

function mountWorkspace() {
  return mount(EditorWorkspace, {
    props: {
      storageKey: 'test-editor',
      sidebarResizeLabel: 'Resize sidebar',
      inspectorResizeLabel: 'Resize inspector',
      initialLeftWidth: 220,
      initialRightWidth: 340,
    },
    slots: {
      sidebar: 'Layers',
      canvas: 'Canvas',
      inspector: 'Inspector',
    },
  });
}

describe('EditorWorkspace', () => {
  beforeEach(() => {
    localStorage.clear();
  });

  it('resizes the sidebar with keyboard input and persists the width', async () => {
    const wrapper = mountWorkspace();
    const separator = wrapper.get('[aria-label="Resize sidebar"]');
    expect(separator.attributes('aria-valuenow')).toBe('220');

    await separator.trigger('keydown', { key: 'ArrowRight' });

    expect(separator.attributes('aria-valuenow')).toBe('236');
    expect(localStorage.getItem('tiktools.editor-workspace.test-editor')).toContain('"left":236');
  });

  it('restores the initial inspector width on double click', async () => {
    localStorage.setItem('tiktools.editor-workspace.test-editor', JSON.stringify({ left: 220, right: 400 }));
    const wrapper = mountWorkspace();
    const separator = wrapper.get('[aria-label="Resize inspector"]');
    expect(separator.attributes('aria-valuenow')).toBe('400');

    await separator.trigger('dblclick');

    expect(separator.attributes('aria-valuenow')).toBe('340');
  });

  it('shows live width feedback while dragging a separator', async () => {
    const wrapper = mountWorkspace();
    const separator = wrapper.get('[aria-label="Resize sidebar"]');
    Object.defineProperty(wrapper.element, 'getBoundingClientRect', {
      value: () => new DOMRect(0, 0, 1200, 700),
    });

    await separator.trigger('pointerdown', { button: 0, clientX: 240 });
    expect(wrapper.get('.editor-workspace__resize-badge').text()).toBe('240 px');

    window.dispatchEvent(new MouseEvent('pointerup'));
    await wrapper.vm.$nextTick();
    expect(defined(localStorage.getItem('tiktools.editor-workspace.test-editor'))).toContain('"left":240');
  });
});
