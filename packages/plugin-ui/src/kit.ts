import { ensurePluginUiUtilityStyles } from './styles.ts';

/** Declarative DOM kit for isolated plugin webviews. Unlike the host-rendered
 * manifest contract, this runs inside the sandboxed plugin document, so the
 * schema may be richer while remaining plain serializable data: plugins compose
 * inputs, selects, tabs, modals and actions instead of hand-writing markup. */

export type PluginKitValue = string | number | boolean;
export type PluginKitSettings = Record<string, unknown>;
export type PluginKitConfig = Record<string, unknown>;

export type PluginKitAction =
  | { type: 'save-settings' }
  | { type: 'execute-action'; actionType: string; config?: PluginKitConfig }
  | { type: 'open-modal'; target: string }
  | { type: 'close-modal'; target: string }
  | { type: 'start-tour'; id: string }
  | { type: 'emit'; event: string; payload?: PluginKitConfig };

interface NodeBase {
  key?: string;
  label?: string;
  title?: string;
}

export type PluginKitNode =
  | (NodeBase & { type: 'stack'; children: PluginKitNode[] })
  | (NodeBase & { type: 'card'; children: PluginKitNode[] })
  | (NodeBase & { type: 'heading'; text: string; level?: 1 | 2 | 3 })
  | (NodeBase & { type: 'text'; text: string })
  | (NodeBase & { type: 'status'; text: string; tone?: 'info' | 'ok' | 'error' })
  | (NodeBase & { type: 'separator' })
  | (NodeBase & {
      type: 'input';
      key: string;
      bind: string;
      inputType?: 'text' | 'url' | 'password' | 'number';
      placeholder?: string;
    })
  | (NodeBase & { type: 'textarea'; key: string; bind: string; placeholder?: string; rows?: number })
  | (NodeBase & {
      type: 'select';
      key: string;
      bind: string;
      options: Array<{ value: string; label: string; disabled?: boolean }>;
    })
  | (NodeBase & { type: 'checkbox'; key: string; bind: string })
  | (NodeBase & { type: 'range'; key: string; bind: string; min?: number; max?: number; step?: number })
  | (NodeBase & { type: 'button'; key: string; action?: PluginKitAction; variant?: 'default' | 'primary' | 'danger' })
  | (NodeBase & {
      type: 'tabs';
      key: string;
      hash?: boolean;
      active?: string;
      tabs: Array<{ id: string; label: string; children: PluginKitNode[] }>;
    })
  | (NodeBase & { type: 'modal'; key: string; title: string; children: PluginKitNode[] });

export interface PluginUiDefinition {
  nodes: PluginKitNode[];
}

export interface PluginUiKitContext {
  settings: PluginKitSettings;
  saveSettings?: (values: PluginKitSettings) => void | Promise<unknown>;
  executeAction?: (actionType: string, config: PluginKitConfig) => void | Promise<unknown>;
  startTour?: (id: string) => void;
  emit?: (event: string, payload: PluginKitConfig) => void;
}

export interface PluginUiKitHandle {
  readonly root: HTMLElement;
  readonly state: PluginKitSettings;
  updateSettings(settings: PluginKitSettings): void;
  showTab(tabsKey: string, tabId: string): void;
  openModal(key: string): void;
  closeModal(key: string): void;
  setText(key: string, text: string): void;
  destroy(): void;
}

const ROOT_CLASSES = 'text-[var(--tk-text)] text-[length:13px]';
const STACK_CLASSES = 'flex min-w-0 flex-col gap-3';
const CARD_CLASSES = 'flex min-w-0 flex-col gap-2 rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-surface)] p-3';
const HEADING_CLASSES = 'm-0 text-[length:15px] leading-[1.3]';
const TEXT_WRAP_CLASSES = 'flex flex-col gap-1';
const MUTED_TEXT_CLASSES = 'm-0 leading-[1.45] text-[var(--tk-muted)]';
const STATUS_CLASSES = 'm-0 leading-[1.45] text-[var(--tk-muted)]';
const STATUS_OK_CLASSES = 'm-0 leading-[1.45] text-[#4ade80]';
const STATUS_ERROR_CLASSES = 'm-0 leading-[1.45] text-[var(--tk-danger)]';
const SEPARATOR_CLASSES = 'my-1 w-full border-0 border-solid border-t border-[var(--tk-border)]';
const FIELD_CLASSES = 'grid grid-cols-[minmax(0,1fr)] gap-1 text-[var(--tk-text)]';
const CHECKBOX_FIELD_CLASSES = 'flex items-center gap-2 text-[var(--tk-text)]';
const FIELD_LABEL_CLASSES = 'text-[var(--tk-muted)]';
const INPUT_CLASSES =
  'box-border min-h-8 w-full rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-field)] px-2 py-1 font-[inherit] text-[length:13px] text-[var(--tk-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const TEXTAREA_CLASSES =
  'box-border min-h-8 min-h-[72px] w-full resize-y rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-field)] px-2 py-1 font-[inherit] text-[length:13px] text-[var(--tk-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const SELECT_CLASSES =
  'box-border min-h-8 w-full rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-field)] py-1 pl-2 pr-7 font-[inherit] text-[length:13px] text-[var(--tk-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const CHECKBOX_CLASSES = 'h-4 w-4 accent-[var(--tk-accent)]';
const BUTTON_CLASSES =
  'min-h-8 cursor-pointer rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-field)] px-3 py-1 font-[inherit] text-[length:13px] text-[var(--tk-text)] hover:border-[var(--tk-accent)] disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const BUTTON_PRIMARY_CLASSES =
  'min-h-8 cursor-pointer rounded-lg border border-solid border-[var(--tk-accent)] bg-[var(--tk-accent)] px-3 py-1 font-[inherit] text-[length:13px] text-[var(--tk-accent-text)] hover:border-[#818cf8] disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const BUTTON_DANGER_CLASSES =
  'min-h-8 cursor-pointer rounded-lg border border-solid border-[var(--tk-danger)] bg-[var(--tk-danger)] px-3 py-1 font-[inherit] text-[length:13px] text-[var(--tk-accent-text)] hover:border-[#f87171] disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-danger)';
const TABS_CLASSES = 'flex min-w-0 flex-col gap-3';
const TAB_LIST_CLASSES = 'flex flex-wrap gap-1.5';
const TAB_CLASSES =
  'min-h-8 cursor-pointer rounded-lg border border-solid border-[var(--tk-border)] bg-transparent px-3 py-1 font-[inherit] text-[length:13px] text-[var(--tk-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const TAB_ACTIVE_CLASSES =
  'min-h-8 cursor-pointer rounded-lg border border-solid border-[var(--tk-accent)] bg-[var(--tk-accent)] px-3 py-1 font-[inherit] text-[length:13px] text-[var(--tk-accent-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)';
const MODAL_BODY_CLASSES = 'mt-3 flex min-w-0 flex-col gap-3';
const TAB_PANEL_CLASSES = 'flex min-w-0 flex-col gap-3 rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-surface)] p-3';
const TAB_PANEL_HIDDEN_CLASSES = 'hidden';
const MODAL_CLASSES = 'max-w-[min(92vw,420px)] rounded-lg border border-solid border-[var(--tk-border)] bg-[var(--tk-bg)] p-4 text-[var(--tk-text)] backdrop:bg-black/55';

const KEY_PATTERN = /^[A-Za-z][A-Za-z0-9_-]{0,63}$/;
const INPUT_TYPES = new Set(['text', 'url', 'password', 'number']);

function validKey(key: string | undefined, required = false): key is string {
  if (key === undefined) return !required;
  return KEY_PATTERN.test(key);
}

function assertKey(key: string | undefined, required = false): void {
  if (!validKey(key, required)) throw new Error(`invalid plugin UI key \`${key ?? '(missing)'}\``);
}

function validateBinding(bind: string): void {
  if (!bind.startsWith('settings.') || bind.length <= 'settings.'.length || bind.includes('__proto__')) {
    throw new Error(`invalid plugin UI binding \`${bind}\``);
  }
}

function validateNodes(nodes: PluginKitNode[], keys = new Set<string>()): void {
  for (const node of nodes) {
    assertKey(node.key);
    if (node.key) {
      if (keys.has(node.key)) throw new Error(`duplicate plugin UI key \`${node.key}\``);
      keys.add(node.key);
    }
    if ('bind' in node) validateBinding(node.bind);
    if ((node.type === 'input' || node.type === 'textarea' || node.type === 'select' || node.type === 'checkbox' || node.type === 'range' || node.type === 'button') && !node.key) {
      throw new Error(`${node.type} nodes need a stable key`);
    }
    if (node.type === 'input' && node.inputType !== undefined && !INPUT_TYPES.has(node.inputType)) {
      throw new Error(`unsupported input type \`${node.inputType}\``);
    }
    if (node.type === 'stack' || node.type === 'card' || node.type === 'modal') validateNodes(node.children, keys);
    if (node.type === 'tabs') {
      assertKey(node.key, true);
      if (!node.tabs.length) throw new Error('tabs nodes need at least one tab');
      for (const tab of node.tabs) {
        assertKey(tab.id, true);
        validateNodes(tab.children, keys);
      }
    }
  }
}

function readPath(source: PluginKitSettings, binding: string): unknown {
  let current: unknown = source;
  for (const segment of binding.slice('settings.'.length).split('.')) {
    if (!current || typeof current !== 'object' || Array.isArray(current)) return undefined;
    current = (current as Record<string, unknown>)[segment];
  }
  return current;
}

function writePath(target: PluginKitSettings, binding: string, value: unknown): void {
  const segments = binding.slice('settings.'.length).split('.');
  let current = target;
  for (const segment of segments.slice(0, -1)) {
    const next = current[segment];
    if (!next || typeof next !== 'object' || Array.isArray(next)) {
      current[segment] = {};
    }
    current = current[segment] as PluginKitSettings;
  }
  const last = segments.at(-1);
  if (last) current[last] = value;
}

function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className: string,
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function controlId(key: string): string {
  return key;
}

function modalId(key: string): string {
  return key;
}

function tabButtonId(tabsKey: string, tabId: string): string {
  return `${tabsKey}-${tabId}`;
}

function tabPanelId(tabsKey: string, tabId: string): string {
  return `${tabsKey}-panel-${tabId}`;
}

export function renderPluginUi(
  root: HTMLElement,
  definition: PluginUiDefinition,
  context: PluginUiKitContext,
): PluginUiKitHandle {
  validateNodes(definition.nodes);
  ensurePluginUiUtilityStyles();
  const state: PluginKitSettings = structuredClone(context.settings);
  const cleanups: Array<() => void> = [];
  const texts = new Map<string, HTMLElement>();
  const tabs = new Map<string, { active: string; initial: string; buttons: Map<string, HTMLButtonElement>; panels: Map<string, HTMLElement>; hash: boolean }>();
  const modals = new Map<string, HTMLDialogElement>();

  function syncControl(control: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement, bind: string): void {
    const value = readPath(state, bind);
    if (control instanceof HTMLInputElement && control.type === 'checkbox') control.checked = value === true;
    else if (control instanceof HTMLInputElement && control.type === 'range') control.value = String(typeof value === 'number' ? value : control.min);
    else if (control instanceof HTMLSelectElement && value === undefined) {
      // Native selects already fall back to their first enabled option; writing
      // an empty string would create a visually blank value that no option owns.
    } else control.value = typeof value === 'string' || typeof value === 'number' ? String(value) : '';
  }

  function syncAllControls(): void {
    for (const control of root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>('[data-plugin-ui-bind]')) {
      const bind = control.dataset.pluginUiBind;
      if (bind) syncControl(control, bind);
    }
  }

  function showTab(tabsKey: string, tabId: string, updateHash = true): void {
    const entry = tabs.get(tabsKey);
    if (!entry || !entry.panels.has(tabId)) return;
    entry.active = tabId;
    for (const [id, button] of entry.buttons) {
      button.setAttribute('aria-selected', String(id === tabId));
      button.className = id === tabId ? TAB_ACTIVE_CLASSES : TAB_CLASSES;
    }
    for (const [id, panel] of entry.panels) {
      panel.hidden = id !== tabId;
      panel.classList.toggle(TAB_PANEL_HIDDEN_CLASSES, id !== tabId);
    }
    if (entry.hash && updateHash && window.location.hash !== `#${tabId}`) window.location.hash = tabId;
  }

  function openModal(key: string): void {
    const dialog = modals.get(key);
    if (dialog && !dialog.open) dialog.showModal();
  }

  function closeModal(key: string): void {
    const dialog = modals.get(key);
    if (dialog?.open) dialog.close();
  }

  async function runAction(node: Extract<PluginKitNode, { type: 'button' }>, button: HTMLButtonElement): Promise<void> {
    const action = node.action ?? { type: 'emit', event: node.key } satisfies PluginKitAction;
    button.disabled = true;
    try {
      if (action.type === 'save-settings') await context.saveSettings?.(structuredClone(state));
      if (action.type === 'execute-action') await context.executeAction?.(action.actionType, action.config ?? {});
      if (action.type === 'open-modal') openModal(action.target);
      if (action.type === 'close-modal') closeModal(action.target);
      if (action.type === 'start-tour') context.startTour?.(action.id);
      if (action.type === 'emit') context.emit?.(action.event, action.payload ?? {});
    } finally {
      button.disabled = false;
    }
  }

  function labeledControl(
    node: NodeBase & { key: string; bind: string; label?: string },
    control: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement,
  ): HTMLElement {
    const checkbox = control instanceof HTMLInputElement && control.type === 'checkbox';
    const wrapper = element('label', checkbox ? CHECKBOX_FIELD_CLASSES : FIELD_CLASSES);
    wrapper.htmlFor = controlId(node.key);
    const caption = element('span', FIELD_LABEL_CLASSES, node.label ?? node.title ?? node.key);
    control.id = controlId(node.key);
    control.dataset.pluginUiBind = node.bind;
    if (checkbox) wrapper.append(control, caption);
    else wrapper.append(caption, control);
    return wrapper;
  }

  function renderChildren(children: PluginKitNode[], parent: HTMLElement): void {
    for (const child of children) parent.append(renderNode(child));
  }

  function renderNode(node: PluginKitNode): HTMLElement {
    if (node.key) assertKey(node.key);
    switch (node.type) {
      case 'stack': {
        const container = element('section', STACK_CLASSES);
        renderChildren(node.children, container);
        return container;
      }
      case 'card': {
        const container = element('section', CARD_CLASSES);
        if (node.title) container.append(element('h2', HEADING_CLASSES, node.title));
        const body = element('div', STACK_CLASSES);
        renderChildren(node.children, body);
        container.append(body);
        return container;
      }
      case 'heading': {
        const level = node.level ?? 2;
        const heading = element(`h${level}` as 'h1' | 'h2' | 'h3', HEADING_CLASSES, node.text);
        if (node.key) {
          heading.id = node.key;
          texts.set(node.key, heading);
        }
        return heading;
      }
      case 'text': {
        const container = element('section', TEXT_WRAP_CLASSES);
        if (node.title) container.append(element('h3', HEADING_CLASSES, node.title));
        const text = element('p', MUTED_TEXT_CLASSES, node.text);
        if (node.key) {
          text.id = node.key;
          texts.set(node.key, text);
        }
        container.append(text);
        return container;
      }
      case 'status': {
        const status = element('p', node.tone === 'ok' ? STATUS_OK_CLASSES : node.tone === 'error' ? STATUS_ERROR_CLASSES : STATUS_CLASSES, node.text);
        status.setAttribute('role', 'status');
        if (node.key) {
          status.id = node.key;
          texts.set(node.key, status);
        }
        return status;
      }
      case 'separator':
        return element('hr', SEPARATOR_CLASSES);
      case 'input': {
        const input = element('input', INPUT_CLASSES);
        input.type = node.inputType ?? 'text';
        input.autocomplete = 'off';
        if (node.placeholder) input.placeholder = node.placeholder;
        input.addEventListener('input', () => {
          writePath(state, node.bind, input.type === 'number' ? Number(input.value) : input.value);
        });
        queueMicrotask(() => syncControl(input, node.bind));
        return labeledControl(node, input);
      }
      case 'textarea': {
        const textarea = element('textarea', TEXTAREA_CLASSES);
        textarea.rows = node.rows ?? 3;
        if (node.placeholder) textarea.placeholder = node.placeholder;
        textarea.addEventListener('input', () => writePath(state, node.bind, textarea.value));
        queueMicrotask(() => syncControl(textarea, node.bind));
        return labeledControl(node, textarea);
      }
      case 'select': {
        const select = element('select', SELECT_CLASSES);
        for (const option of node.options) {
          const item = element('option', '', option.label);
          item.value = option.value;
          item.disabled = option.disabled === true;
          select.append(item);
        }
        select.addEventListener('change', () => writePath(state, node.bind, select.value));
        queueMicrotask(() => syncControl(select, node.bind));
        return labeledControl(node, select);
      }
      case 'checkbox': {
        const input = element('input', CHECKBOX_CLASSES);
        input.type = 'checkbox';
        input.addEventListener('change', () => writePath(state, node.bind, input.checked));
        queueMicrotask(() => syncControl(input, node.bind));
        return labeledControl(node, input);
      }
      case 'range': {
        const input = element('input', INPUT_CLASSES);
        input.type = 'range';
        input.min = String(node.min ?? 0);
        input.max = String(node.max ?? 1);
        input.step = String(node.step ?? 0.01);
        input.addEventListener('input', () => writePath(state, node.bind, Number(input.value)));
        queueMicrotask(() => syncControl(input, node.bind));
        return labeledControl(node, input);
      }
      case 'button': {
        const button = element('button', node.variant === 'primary' ? BUTTON_PRIMARY_CLASSES : node.variant === 'danger' ? BUTTON_DANGER_CLASSES : BUTTON_CLASSES, node.title ?? node.label ?? node.key);
        button.type = 'button';
        button.id = node.key;
        button.addEventListener('click', () => void runAction(node, button));
        return button;
      }
      case 'tabs': {
        const container = element('section', TABS_CLASSES);
        const list = element('div', TAB_LIST_CLASSES);
        list.setAttribute('role', 'tablist');
        const initial = node.active ?? node.tabs[0]?.id ?? '';
        const entry = { active: initial, initial, buttons: new Map<string, HTMLButtonElement>(), panels: new Map<string, HTMLElement>(), hash: node.hash === true };
        tabs.set(node.key, entry);
        const panels = element('div', TABS_CLASSES);
        for (const tab of node.tabs) {
          const button = element('button', TAB_CLASSES, tab.label);
          button.type = 'button';
          button.id = tabButtonId(node.key, tab.id);
          button.setAttribute('role', 'tab');
          button.setAttribute('aria-controls', tabPanelId(node.key, tab.id));
          button.addEventListener('click', () => showTab(node.key, tab.id));
          entry.buttons.set(tab.id, button);
          list.append(button);
          const panel = element('section', TAB_PANEL_CLASSES);
          panel.id = tabPanelId(node.key, tab.id);
          panel.setAttribute('role', 'tabpanel');
          panel.setAttribute('aria-labelledby', button.id);
          panel.hidden = tab.id !== initial;
          panel.classList.toggle(TAB_PANEL_HIDDEN_CLASSES, panel.hidden);
          renderChildren(tab.children, panel);
          entry.panels.set(tab.id, panel);
          panels.append(panel);
        }
        container.append(list, panels);
        queueMicrotask(() => {
          const routed = entry.hash ? window.location.hash.slice(1) : '';
          showTab(node.key, entry.panels.has(routed) ? routed : entry.active, false);
        });
        return container;
      }
      case 'modal': {
        const dialog = element('dialog', MODAL_CLASSES);
        dialog.id = modalId(node.key);
        dialog.setAttribute('aria-labelledby', `${node.key}-title`);
        dialog.append(element('h2', HEADING_CLASSES, node.title));
        dialog.firstElementChild?.setAttribute('id', `${node.key}-title`);
        const body = element('div', MODAL_BODY_CLASSES);
        renderChildren(node.children, body);
        dialog.append(body);
        modals.set(node.key, dialog);
        return dialog;
      }
    }
  }

  root.textContent = '';
  const container = element('div', ROOT_CLASSES);
  renderChildren(definition.nodes, container);
  root.append(container);
  queueMicrotask(syncAllControls);

  const onHashChange = (): void => {
    const id = window.location.hash.slice(1);
    for (const [key, entry] of tabs) {
      const target = id || entry.initial;
      if (entry.hash && entry.panels.has(target)) showTab(key, target, false);
    }
  };
  window.addEventListener('hashchange', onHashChange);
  cleanups.push(() => window.removeEventListener('hashchange', onHashChange));

  return {
    root,
    state,
    updateSettings(settings) {
      for (const key of Object.keys(state)) delete state[key];
      Object.assign(state, structuredClone(settings));
      syncAllControls();
    },
    showTab: (tabsKey, tabId) => showTab(tabsKey, tabId),
    openModal,
    closeModal,
    setText(key, text) {
      const target = texts.get(key);
      if (target) target.textContent = text;
    },
    destroy() {
      for (const cleanup of cleanups) cleanup();
      root.textContent = '';
    },
  };
}
