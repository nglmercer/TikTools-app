import { afterEach, expect, test, vi } from 'vitest';

import { registerPluginGuide } from '@tiktools/plugin-ui/guides';
import { renderPluginUi, type PluginUiDefinition } from '@tiktools/plugin-ui/kit';
import { expectElement } from '../support/dom.ts';

function root(): HTMLElement {
  document.body.innerHTML = '<main id="app"></main>';
  return expectElement(document.body, '#app', HTMLElement);
}

function definition(): PluginUiDefinition {
  return {
    nodes: [
      {
        type: 'tabs',
        key: 'tab',
        hash: true,
        tabs: [
          {
            id: 'general',
            label: 'General',
            children: [
              { type: 'status', key: 'server-status', text: 'Server: loading' },
              { type: 'input', key: 'server-url', bind: 'settings.serverUrl', label: 'Server URL' },
              {
                type: 'select',
                key: 'voice',
                bind: 'settings.voice',
                label: 'Voice quality',
                options: [
                  { value: 'standard', label: 'Standard' },
                  { value: 'quality', label: 'Quality' },
                ],
              },
              { type: 'checkbox', key: 'enabled', bind: 'settings.enabled', label: 'Enable automation' },
              { type: 'button', key: 'save', title: 'Save', action: { type: 'save-settings' } },
            ],
          },
          {
            id: 'advanced',
            label: 'Advanced',
            children: [
              {
                type: 'button',
                key: 'open-modal',
                title: 'Open modal settings',
                action: { type: 'open-modal', target: 'guide-modal' },
              },
            ],
          },
        ],
      },
      {
        type: 'modal',
        key: 'guide-modal',
        title: 'Modal settings',
        children: [
          { type: 'input', key: 'modal-token', bind: 'settings.token', label: 'Access token' },
          {
            type: 'select',
            key: 'modal-theme',
            bind: 'settings.theme',
            label: 'Overlay theme',
            options: [
              { value: 'light', label: 'Light' },
              { value: 'dark', label: 'Dark' },
            ],
          },
          {
            type: 'button',
            key: 'close-modal',
            title: 'Close modal',
            action: { type: 'close-modal', target: 'guide-modal' },
          },
        ],
      },
    ],
  };
}

afterEach(() => {
  document.body.innerHTML = '';
  window.location.hash = '';
});

test('renders controls with stable ids and saves declarative settings bindings', async () => {
  // Arrange: one declarative tree with initial host settings.
  const saveSettings = vi.fn();
  const view = renderPluginUi(root(), definition(), {
    settings: { serverUrl: 'http://127.0.0.1:8080', voice: 'standard', enabled: false },
    saveSettings,
  });
  await vi.waitFor(() => {
    expect(expectElement(document.body, '#server-url', HTMLInputElement).value).toBe('http://127.0.0.1:8080');
  });

  // Act: edit controls exactly as a user would and press the declarative save button.
  const input = expectElement(document.body, '#server-url', HTMLInputElement);
  input.value = 'http://localhost:9000';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  const select = expectElement(document.body, '#voice', HTMLSelectElement);
  select.value = 'quality';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  const enabled = expectElement(document.body, '#enabled', HTMLInputElement);
  enabled.checked = true;
  enabled.dispatchEvent(new Event('change', { bubbles: true }));
  expectElement(document.body, '#save', HTMLButtonElement).click();
  await Promise.resolve();

  // Assert: rendering uses injected Rust-generated utilities rather than tk-* component CSS.
  expect(document.getElementById('tiktools-plugin-ui-utilitycss')).not.toBeNull();
  const rootClasses = Array.from(view.root.firstElementChild?.classList ?? []);
  expect(rootClasses.some((name) => name.startsWith('tk-'))).toBe(false);
  expect(rootClasses).toContain('ui-plugin-root');
  expect(saveSettings).toHaveBeenCalledWith({
    serverUrl: 'http://localhost:9000',
    voice: 'quality',
    enabled: true,
  });
  view.destroy();
});

test('controls tabs through hash routes and modal actions through stable keys', async () => {
  // Arrange: render a hash-routed tree and verify the initial general tab.
  const view = renderPluginUi(root(), definition(), { settings: {} });
  const tab = (label: string) => {
    const button = Array.from(view.root.querySelectorAll('button[role=tab]')).find((item) => item.textContent === label);
    if (!(button instanceof HTMLButtonElement)) throw new Error(`Missing tab: ${label}`);
    return button;
  };
  const general = tab('General');
  const advanced = tab('Advanced');
  const hasHiddenPanel = (button: HTMLButtonElement) => {
    const id = button.getAttribute('aria-controls');
    if (!id) throw new Error('Tab does not identify its panel');
    return expectElement(view.root, `#${id}`, HTMLElement).hidden;
  };
  await vi.waitFor(() => {
    expect(general.getAttribute('aria-selected')).toBe('true');
  });

  // Act: move to Advanced, open the modal, then use the same controller a tour prepare uses.
  advanced.click();
  expectElement(document.body, '#open-modal', HTMLButtonElement).click();
  await Promise.resolve();

  // Assert: hash state, tab visibility and native modal state stay synchronized.
  expect(window.location.hash).toBe('#advanced');
  expect(advanced.getAttribute('aria-selected')).toBe('true');
  expect(hasHiddenPanel(advanced)).toBe(false);
  expect(hasHiddenPanel(general)).toBe(true);
  expect(expectElement(document.body, '#guide-modal', HTMLDialogElement).open).toBe(true);
  window.location.hash = '';
  window.dispatchEvent(new HashChangeEvent('hashchange'));
  await vi.waitFor(() => {
    expect(general.getAttribute('aria-selected')).toBe('true');
  });
  advanced.click();
  view.closeModal('guide-modal');
  view.showTab('tab', 'general');
  expect(expectElement(document.body, '#guide-modal', HTMLDialogElement).open).toBe(false);
  expect(general.getAttribute('aria-selected')).toBe('true');
  view.destroy();
});

test('keeps the native first select option when settings have no value yet', async () => {
  // Arrange: the broker has not stored a voice yet.
  const view = renderPluginUi(root(), definition(), { settings: {} });
  await vi.waitFor(() => expect(expectElement(document.body, '#voice', HTMLSelectElement).value).toBe('standard'));

  // Assert: a missing setting does not become a blank non-option value.
  expect(expectElement(document.body, '#modal-theme', HTMLSelectElement).value).toBe('light');
  view.destroy();
});

test('registers iframe-owned guides with the host catalog', () => {
  const announcements: unknown[] = [];
  const broker = {
    announceGuides: (guides: unknown) => announcements.push(guides),
    onTourStart: () => () => undefined,
    watchLocale: () => () => undefined,
  };
  const handle = registerPluginGuide(broker, {
    id: 'full-guide',
    title: 'Guide',
    description: 'Demo',
    labels: { next: 'Next', back: 'Back', done: 'Done', skip: 'Skip' },
    steps: () => [],
  });
  expect(announcements).toHaveLength(1);
  handle.dispose();
});
