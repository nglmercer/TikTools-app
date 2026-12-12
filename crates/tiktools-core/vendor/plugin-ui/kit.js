import { ensurePluginUiUtilityStyles } from "./styles.js";
const ROOT_CLASSES = 'ui-plugin-root';
const STACK_CLASSES = 'ui-plugin-stack';
const CARD_CLASSES = 'ui-plugin-card';
const HEADING_CLASSES = 'ui-plugin-heading';
const TEXT_WRAP_CLASSES = 'ui-plugin-text-wrap';
const MUTED_TEXT_CLASSES = 'ui-plugin-muted';
const STATUS_CLASSES = 'ui-plugin-muted';
const STATUS_OK_CLASSES = 'ui-plugin-status-ok';
const STATUS_ERROR_CLASSES = 'ui-plugin-status-error';
const SEPARATOR_CLASSES = 'ui-plugin-separator';
const FIELD_CLASSES = 'ui-plugin-field';
const CHECKBOX_FIELD_CLASSES = 'ui-plugin-checkbox-field';
const FIELD_LABEL_CLASSES = 'ui-plugin-field-label';
const INPUT_CLASSES = 'ui-plugin-input';
const TEXTAREA_CLASSES = 'ui-plugin-textarea';
const SELECT_CLASSES = 'ui-plugin-select';
const CHECKBOX_CLASSES = 'ui-plugin-checkbox';
const BUTTON_CLASSES = 'ui-plugin-button';
const BUTTON_PRIMARY_CLASSES = 'ui-plugin-button-primary';
const BUTTON_DANGER_CLASSES = 'ui-plugin-button-danger';
const TABS_CLASSES = 'ui-plugin-tabs';
const TAB_LIST_CLASSES = 'ui-plugin-tab-list';
const TAB_CLASSES = 'ui-plugin-tab';
const TAB_ACTIVE_CLASSES = 'ui-plugin-tab-active';
const MODAL_BODY_CLASSES = 'ui-plugin-modal-body';
const TAB_PANEL_CLASSES = 'ui-plugin-tab-panel';
const TAB_PANEL_HIDDEN_CLASSES = 'hidden';
const MODAL_CLASSES = 'ui-plugin-modal';
const KEY_PATTERN = /^[A-Za-z][A-Za-z0-9_-]{0,63}$/;
const INPUT_TYPES = new Set(['text', 'url', 'password', 'number']);
function validKey(key, required = false) {
    if (key === undefined)
        return !required;
    return KEY_PATTERN.test(key);
}
function assertKey(key, required = false) {
    if (!validKey(key, required))
        throw new Error(`invalid plugin UI key \`${key ?? '(missing)'}\``);
}
function validateNodes(nodes, keys = new Set()) {
    for (const node of nodes) {
        assertKey(node.key);
        if (node.key) {
            if (keys.has(node.key))
                throw new Error(`duplicate plugin UI key \`${node.key}\``);
            keys.add(node.key);
        }
        if ('bind' in node)
            pathSegments(node.bind);
        if ((node.type === 'input' || node.type === 'textarea' || node.type === 'select' || node.type === 'checkbox' || node.type === 'range' || node.type === 'button') && !node.key) {
            throw new Error(`${node.type} nodes need a stable key`);
        }
        if (node.type === 'input' && node.inputType !== undefined && !INPUT_TYPES.has(node.inputType)) {
            throw new Error(`unsupported input type \`${node.inputType}\``);
        }
        if (node.type === 'stack' || node.type === 'card' || node.type === 'modal')
            validateNodes(node.children, keys);
        if (node.type === 'tabs') {
            assertKey(node.key, true);
            if (!node.tabs.length)
                throw new Error('tabs nodes need at least one tab');
            const tabIds = new Set();
            for (const tab of node.tabs) {
                assertKey(tab.id, true);
                if (tabIds.has(tab.id))
                    throw new Error(`duplicate plugin UI tab id \`${tab.id}\``);
                tabIds.add(tab.id);
                validateNodes(tab.children, keys);
            }
        }
    }
}
function objectRecord(value) {
    return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}
function arrayIndex(container, segment) {
    if (!/^(0|[1-9][0-9]*)$/.test(segment))
        return undefined;
    const index = Number(segment);
    return index < container.length && Object.hasOwn(container, index) ? index : undefined;
}
function isSettingsContainer(value) {
    return Array.isArray(value) || objectRecord(value);
}
function readSetting(container, segment) {
    if (Array.isArray(container)) {
        const index = arrayIndex(container, segment);
        return index === undefined ? undefined : container[index];
    }
    return Object.hasOwn(container, segment) ? container[segment] : undefined;
}
function readPath(source, binding) {
    let current = source;
    for (const segment of pathSegments(binding)) {
        if (!isSettingsContainer(current))
            return undefined;
        current = readSetting(current, segment);
    }
    return current;
}
function pathSegments(binding) {
    const prefix = 'settings.';
    if (!binding.startsWith(prefix))
        throw new Error(`invalid plugin UI binding \`${binding}\``);
    const segments = binding.slice(prefix.length).split('.');
    if (segments.some((segment) => !segment))
        throw new Error(`invalid plugin UI binding \`${binding}\``);
    if (segments.some((segment) => segment.includes('__proto__') || segment === 'constructor' || segment === 'prototype')) {
        throw new Error(`unsafe settings path \`${binding}\``);
    }
    return segments;
}
function writePath(target, binding, value) {
    const segments = pathSegments(binding);
    let current = target;
    for (const [depth, segment] of segments.entries()) {
        const leaf = depth === segments.length - 1;
        const index = Array.isArray(current) ? arrayIndex(current, segment) : undefined;
        if (Array.isArray(current) && index === undefined)
            return false;
        const existing = readSetting(current, segment);
        if (!leaf && isSettingsContainer(existing)) {
            current = existing;
            continue;
        }
        // Build an absent branch off to the side. Never replace an existing
        // primitive or array shape merely because a binding cannot traverse it.
        if (!leaf && existing !== undefined)
            return false;
        const replacement = leaf ? value : segments.slice(depth + 1)
            .reduceRight((nested, key) => ({ [key]: nested }), value);
        if (Array.isArray(current) && index !== undefined)
            current[index] = replacement;
        else if (objectRecord(current))
            current[segment] = replacement;
        return true;
    }
    return false;
}
function element(tag, className, text) {
    const node = document.createElement(tag);
    if (className)
        node.className = className;
    if (text !== undefined)
        node.textContent = text;
    return node;
}
function controlId(key) {
    return key;
}
function modalId(key) {
    return key;
}
// Public keys must start with a letter. Prefix the owner length so that
// owner/child keys containing dashes cannot alias another generated ID.
function generatedId(kind, owner, child = '') {
    return `__plugin-ui-${kind}-${owner.length}-${owner}-${child}`;
}
export function renderPluginUi(root, definition, context) {
    validateNodes(definition.nodes);
    ensurePluginUiUtilityStyles();
    const state = structuredClone(context.settings);
    const cleanups = [];
    const texts = new Map();
    const tabs = new Map();
    const modals = new Map();
    const boundControls = new Map();
    const resetSelects = new WeakSet();
    function syncControl(control, bind) {
        const value = readPath(state, bind);
        if (control instanceof HTMLInputElement && control.type === 'checkbox')
            control.checked = value === true;
        else if (control instanceof HTMLInputElement && control.type === 'range')
            control.value = String(typeof value === 'number' ? value : control.min);
        else if (control instanceof HTMLSelectElement) {
            const selectValue = typeof value === 'string' || typeof value === 'number' ? String(value) : undefined;
            // Keep a missing value visibly unset so selecting the first real option
            // always dispatches a change, without silently adding a setting.
            const options = Array.from(control.options);
            const index = options.findIndex((option, index) => index > 0 && option.value === selectValue);
            if (index >= 0) {
                resetSelects.delete(control);
                control.selectedIndex = index;
            }
            else if (value === undefined && !resetSelects.has(control)) {
                // Preserve the original initial display for unconfigured controls.
                const fallback = options.findIndex((option) => !option.disabled);
                control.selectedIndex = Math.max(0, fallback);
            }
            else {
                control.selectedIndex = 0;
            }
        }
        else
            control.value = typeof value === 'string' || typeof value === 'number' ? String(value) : '';
    }
    function syncAllControls() {
        for (const [bind, controls] of boundControls) {
            for (const control of controls)
                syncControl(control, bind);
        }
    }
    function writeControl(control, bind, value) {
        if (!writePath(state, bind, value)) {
            syncControl(control, bind);
            return;
        }
        for (const peer of boundControls.get(bind) ?? []) {
            if (peer !== control)
                syncControl(peer, bind);
        }
    }
    function showTab(tabsKey, tabId, updateHash = true) {
        const entry = tabs.get(tabsKey);
        if (!entry || !entry.panels.has(tabId))
            return;
        entry.active = tabId;
        for (const [id, button] of entry.buttons) {
            button.setAttribute('aria-selected', String(id === tabId));
            button.className = id === tabId ? TAB_ACTIVE_CLASSES : TAB_CLASSES;
        }
        for (const [id, panel] of entry.panels) {
            panel.hidden = id !== tabId;
            panel.classList.toggle(TAB_PANEL_HIDDEN_CLASSES, id !== tabId);
        }
        if (entry.hash && updateHash && window.location.hash !== `#${tabId}`)
            window.location.hash = tabId;
    }
    function openModal(key) {
        const dialog = modals.get(key);
        if (dialog && !dialog.open)
            dialog.showModal();
    }
    function closeModal(key) {
        const dialog = modals.get(key);
        if (dialog?.open)
            dialog.close();
    }
    async function runAction(node, button, feedback) {
        const action = node.action ?? { type: 'emit', event: node.key };
        button.disabled = true;
        try {
            if (action.type === 'save-settings')
                await context.saveSettings?.(structuredClone(state));
            if (action.type === 'execute-action') {
                const outcome = await context.executeAction?.(action.actionType, action.config ?? {});
                if (objectRecord(outcome) && outcome.ok === false) {
                    const message = typeof outcome.error === 'string' && outcome.error.trim() ? outcome.error
                        : typeof outcome.summary === 'string' && outcome.summary.trim() ? outcome.summary
                            : 'Plugin action failed';
                    throw new Error(message);
                }
            }
            if (action.type === 'open-modal')
                openModal(action.target);
            if (action.type === 'close-modal')
                closeModal(action.target);
            if (action.type === 'start-tour')
                await context.startTour?.(action.id);
            if (action.type === 'emit')
                await context.emit?.(action.event, action.payload ?? {});
            feedback.textContent = '';
            feedback.remove();
            button.removeAttribute('aria-describedby');
        }
        catch (error) {
            if (root.contains(button)) {
                // Attach the live region before updating it so the failure is announced.
                if (!feedback.parentElement)
                    button.insertAdjacentElement('afterend', feedback);
                feedback.textContent = error instanceof Error && error.message ? error.message : 'Plugin action failed';
                button.setAttribute('aria-describedby', feedback.id);
            }
        }
        finally {
            button.disabled = false;
        }
    }
    function labeledControl(node, control) {
        const checkbox = control instanceof HTMLInputElement && control.type === 'checkbox';
        const wrapper = element('label', checkbox ? CHECKBOX_FIELD_CLASSES : FIELD_CLASSES);
        wrapper.htmlFor = controlId(node.key);
        const caption = element('span', FIELD_LABEL_CLASSES, node.label ?? node.title ?? node.key);
        control.id = controlId(node.key);
        control.dataset.pluginUiBind = node.bind;
        const controls = boundControls.get(node.bind) ?? new Set();
        controls.add(control);
        boundControls.set(node.bind, controls);
        if (checkbox)
            wrapper.append(control, caption);
        else
            wrapper.append(caption, control);
        return wrapper;
    }
    function renderChildren(children, parent) {
        for (const child of children)
            parent.append(renderNode(child));
    }
    function renderNode(node) {
        if (node.key)
            assertKey(node.key);
        switch (node.type) {
            case 'stack': {
                const container = element('section', STACK_CLASSES);
                renderChildren(node.children, container);
                return container;
            }
            case 'card': {
                const container = element('section', CARD_CLASSES);
                if (node.title)
                    container.append(element('h2', HEADING_CLASSES, node.title));
                const body = element('div', STACK_CLASSES);
                renderChildren(node.children, body);
                container.append(body);
                return container;
            }
            case 'heading': {
                const level = node.level ?? 2;
                const tag = level === 1 ? 'h1' : level === 2 ? 'h2' : 'h3';
                const heading = element(tag, HEADING_CLASSES, node.text);
                if (node.key) {
                    heading.id = node.key;
                    texts.set(node.key, heading);
                }
                return heading;
            }
            case 'text': {
                const container = element('section', TEXT_WRAP_CLASSES);
                if (node.title)
                    container.append(element('h3', HEADING_CLASSES, node.title));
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
                if (node.placeholder)
                    input.placeholder = node.placeholder;
                input.addEventListener('input', () => {
                    writeControl(input, node.bind, input.type === 'number' ? Number(input.value) : input.value);
                });
                return labeledControl(node, input);
            }
            case 'textarea': {
                const textarea = element('textarea', TEXTAREA_CLASSES);
                textarea.rows = node.rows ?? 3;
                if (node.placeholder)
                    textarea.placeholder = node.placeholder;
                textarea.addEventListener('input', () => writeControl(textarea, node.bind, textarea.value));
                return labeledControl(node, textarea);
            }
            case 'select': {
                const select = element('select', SELECT_CLASSES);
                // A disabled blank placeholder has no save value and no localized
                // text requirement. The wrapping label still names the control.
                const unset = element('option', '', '');
                unset.disabled = true;
                unset.hidden = true;
                unset.value = '';
                select.append(unset);
                for (const option of node.options) {
                    const item = element('option', '', option.label);
                    item.value = option.value;
                    item.disabled = option.disabled === true;
                    select.append(item);
                }
                select.addEventListener('change', () => {
                    if (select.selectedIndex > 0)
                        writeControl(select, node.bind, select.value);
                });
                return labeledControl(node, select);
            }
            case 'checkbox': {
                const input = element('input', CHECKBOX_CLASSES);
                input.type = 'checkbox';
                input.addEventListener('change', () => writeControl(input, node.bind, input.checked));
                return labeledControl(node, input);
            }
            case 'range': {
                const input = element('input', INPUT_CLASSES);
                input.type = 'range';
                input.min = String(node.min ?? 0);
                input.max = String(node.max ?? 1);
                input.step = String(node.step ?? 0.01);
                input.addEventListener('input', () => writeControl(input, node.bind, Number(input.value)));
                return labeledControl(node, input);
            }
            case 'button': {
                const button = element('button', node.variant === 'primary' ? BUTTON_PRIMARY_CLASSES : node.variant === 'danger' ? BUTTON_DANGER_CLASSES : BUTTON_CLASSES, node.title ?? node.label ?? node.key);
                button.type = 'button';
                button.id = node.key;
                const feedback = element('p', STATUS_ERROR_CLASSES);
                feedback.id = generatedId('action-error', node.key);
                feedback.setAttribute('role', 'alert');
                button.addEventListener('click', () => void runAction(node, button, feedback));
                return button;
            }
            case 'tabs': {
                const container = element('section', TABS_CLASSES);
                const list = element('div', TAB_LIST_CLASSES);
                list.setAttribute('role', 'tablist');
                const initial = node.active ?? node.tabs[0]?.id ?? '';
                const entry = { active: initial, initial, buttons: new Map(), panels: new Map(), hash: node.hash === true };
                tabs.set(node.key, entry);
                const panels = element('div', TABS_CLASSES);
                for (const tab of node.tabs) {
                    const button = element('button', TAB_CLASSES, tab.label);
                    button.type = 'button';
                    button.id = generatedId('tab', node.key, tab.id);
                    button.setAttribute('role', 'tab');
                    button.setAttribute('aria-controls', generatedId('panel', node.key, tab.id));
                    button.addEventListener('click', () => showTab(node.key, tab.id));
                    entry.buttons.set(tab.id, button);
                    list.append(button);
                    const panel = element('section', TAB_PANEL_CLASSES);
                    panel.id = generatedId('panel', node.key, tab.id);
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
                const title = element('h2', HEADING_CLASSES, node.title);
                title.id = generatedId('modal-title', node.key);
                dialog.setAttribute('aria-labelledby', title.id);
                dialog.append(title);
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
    syncAllControls();
    const onHashChange = () => {
        const id = window.location.hash.slice(1);
        for (const [key, entry] of tabs) {
            const target = id || entry.initial;
            if (entry.hash && entry.panels.has(target))
                showTab(key, target, false);
        }
    };
    window.addEventListener('hashchange', onHashChange);
    cleanups.push(() => window.removeEventListener('hashchange', onHashChange));
    return {
        root,
        state,
        updateSettings(settings) {
            const replacement = structuredClone(settings);
            for (const [bind, controls] of boundControls) {
                if (readPath(replacement, bind) !== undefined)
                    continue;
                if (readPath(state, bind) === undefined)
                    continue;
                for (const control of controls) {
                    if (control instanceof HTMLSelectElement)
                        resetSelects.add(control);
                }
            }
            for (const key of Object.keys(state))
                delete state[key];
            Object.assign(state, replacement);
            syncAllControls();
        },
        showTab: (tabsKey, tabId) => showTab(tabsKey, tabId),
        openModal,
        closeModal,
        setText(key, text) {
            const target = texts.get(key);
            if (target)
                target.textContent = text;
        },
        destroy() {
            for (const cleanup of cleanups)
                cleanup();
            boundControls.clear();
            root.textContent = '';
        },
    };
}
