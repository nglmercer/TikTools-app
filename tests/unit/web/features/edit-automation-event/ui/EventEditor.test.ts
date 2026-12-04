import { DOMWrapper, enableAutoUnmount, type VueWrapper } from '@vue/test-utils';
import { afterEach, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';
import type { EventFilter, LiveAction, LiveEvent } from '../../../../../../src/automation/behavior/types.ts';
import { cloneRecord, createEvent } from '@/entities/automation/lib/automation-records.ts';
import { i18n } from '@/shared/i18n/i18n.ts';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import EventEditor from '../../../../../../src/web/features/edit-automation-event/ui/EventEditor.vue';
import { ACTION_TYPE, EVENT_KIND, defined } from '../../../../../shared/index.ts';

enableAutoUnmount(afterEach);
const t = (key: string) => i18n.global.t(key);
function button(wrapper: VueWrapper, key: string) {
  return defined(wrapper.findAll('button').find((item) => item.attributes('aria-label') === t(key)));
}
function mountEditor() {
  const event: LiveEvent = { ...createEvent('Original'), trigger: EVENT_KIND.tiktokChat, actionIds: ['first', 'second'] };
  const actions: LiveAction[] = ['first', 'second'].map((id) => ({
    schemaVersion: 2, id, name: id, enabled: true, typeId: ACTION_TYPE.coreLog, config: { message: id },
  }));
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions, eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  return { event, wrapper };
}

it('combines action ordering, run mode and cooldown edits into one draft before explicit save', async () => {
  const { event, wrapper } = mountEditor();
  await wrapper.get('input[placeholder="' + t('automations.editor.name') + '"]').setValue('Edited');
  await button(wrapper, 'automations.event.reorder').trigger('keydown', { key: 'ArrowDown' });
  await button(wrapper, 'automations.event.random').trigger('click');
  const cooldown = wrapper.get('input[role="spinbutton"]');
  await cooldown.setValue('5');
  await cooldown.trigger('blur');
  await button(wrapper, 'automations.event.scopeGlobal').trigger('click');
  expect(wrapper.emitted('save')).toBeUndefined();
  await button(wrapper, 'automations.editor.save').trigger('click');
  const saved = defined(defined(wrapper.emitted<[LiveEvent]>('save'))[0])[0];
  expect(saved).toMatchObject({ name: 'Edited', actionIds: ['second', 'first'], runMode: 'random', cooldownMs: 5000, cooldownScope: 'global' });
  expect(event).toMatchObject({ name: 'Original', actionIds: ['first', 'second'], runMode: 'all', cooldownMs: 0 });
  await wrapper.setProps({ event: cloneRecord(saved) });
  expect(button(wrapper, 'automations.editor.save').attributes('disabled')).toBeUndefined();
  await button(wrapper, 'automations.editor.discard').trigger('click');
  expect(button(wrapper, 'automations.editor.save').attributes('disabled')).toBeDefined();
  expect(defined(defined(wrapper.emitted('change')).at(-1))[0]).toEqual(event);
});

it('reorders actions by dragging the grip with a pointer', async () => {
  const { wrapper } = mountEditor();
  const rows = wrapper.findAll('[data-action-id]');
  expect(rows).toHaveLength(2);
  rows.forEach((row, index) => {
    row.element.getBoundingClientRect = () => new DOMRect(0, index * 40, 0, 40);
  });
  const grip = button(wrapper, 'automations.event.reorder');
  await grip.trigger('pointerdown', { button: 0, pointerId: 1, clientY: 0 });
  await grip.trigger('pointermove', { clientY: 50 });
  await grip.trigger('pointerup', {});
  expect(wrapper.findAll('[data-action-id]').map((row) => row.attributes('data-action-id'))).toEqual(['second', 'first']);
  await button(wrapper, 'automations.editor.save').trigger('click');
  expect(defined(defined(wrapper.emitted<[LiveEvent]>('save'))[0])[0].actionIds).toEqual(['second', 'first']);
});

it('duplicates a condition right below itself from the row action menu', async () => {
  const filters: EventFilter[] = [
    { path: 'event.data.text', operator: 'starts-with', value: '!play' },
  ];
  const event: LiveEvent = { ...createEvent('Original'), enabled: true, trigger: EVENT_KIND.tiktokChat, filters };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  await button(wrapper, 'automations.conditions.actions').trigger('click');
  await nextTick();
  const item = defined([...document.querySelectorAll<HTMLElement>('[role="menuitem"]')]
    .find((entry) => entry.textContent === t('automations.conditions.duplicate')));
  item.click();
  await nextTick();
  const changed = defined(defined(wrapper.emitted<[LiveEvent]>('change')).at(-1))[0];
  expect(changed.filters).toEqual([filters[0], filters[0]]);
  expect(changed.filters[0]).not.toBe(changed.filters[1]);
});

it('combines conditions with one global AND/OR toggle and no false missing-value warning', async () => {
  const filters: EventFilter[] = [
    { path: 'event.data.text', operator: 'starts-with', value: '!play' },
    { path: 'event.data.text', operator: 'contains', value: 'vip' },
  ];
  const event: LiveEvent = { ...createEvent('Original'), enabled: true, trigger: EVENT_KIND.tiktokChat, filters };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  expect(wrapper.text()).not.toContain(t('automations.conditions.missing'));
  const toggle = defined(wrapper.findAll('button[role="combobox"]')
    .find((item) => item.attributes('aria-label') === t('automations.conditions.matchMode')));
  await toggle.trigger('click');
  await nextTick();
  const option = defined([...document.querySelectorAll<HTMLElement>('[role="option"]')]
    .find((item) => item.textContent?.trim() === t('automations.conditions.matchAny')));
  option.click();
  await nextTick();
  const changed = defined(defined(wrapper.emitted<[LiveEvent]>('change')).at(-1))[0];
  expect(changed.matchMode).toBe('or');
  expect(changed.filters).toEqual(filters);
});

it('configures a condition template and discards it with the other unsaved edits', async () => {
  const { event, wrapper } = mountEditor();
  await wrapper.get('input[placeholder="' + t('automations.editor.name') + '"]').setValue(t('packages.categories.moderation'));
  await button(wrapper, 'automations.conditions.templates').trigger('click');
  const choice = defined([...document.querySelectorAll<HTMLElement>('[role="menuitem"]')]
    .find((item) => item.textContent?.trim() === t('automations.moderation.high')));
  choice.click();
  await nextTick();
  const dialog = new DOMWrapper(defined(document.querySelector<HTMLDialogElement>('dialog[open]')));
  await dialog.get('input').setValue('0.75');
  await defined(dialog.findAll('button').find((item) => item.text() === t('automations.conditions.apply'))).trigger('click');
  const changed = defined(defined(wrapper.emitted<[LiveEvent]>('change')).at(-1))[0];
  expect(changed.name).toBe(t('packages.categories.moderation'));
  expect(changed.filters).toEqual([
    { path: 'event.intel.providers.moderation.comment.moderation.severity', operator: 'eq', value: 'low' },
    { path: 'event.intel.providers.moderation.comment.moderation.confidence', operator: 'gte', value: '0.75' },
  ]);
  expect(event.filters).toEqual([]);
  expect(wrapper.emitted('save')).toBeUndefined();
  await button(wrapper, 'automations.editor.discard').trigger('click');
  expect(defined(defined(wrapper.emitted('change')).at(-1))[0]).toEqual(event);
  expect(defined(wrapper.emitted('update:dirty')).at(-1)).toEqual([false]);
});

it('does not mark a brand-new event as unsaved until it is edited', async () => {
  const event = createEvent('New event');
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, isNew: true, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  await nextTick();
  expect(wrapper.text()).not.toContain(t('automations.editor.unsaved'));
  expect(button(wrapper, 'automations.editor.save').attributes('disabled')).toBeUndefined();
  await wrapper.get('input[placeholder="' + t('automations.editor.name') + '"]').setValue('Renamed');
  await nextTick();
  expect(defined(wrapper.emitted('update:dirty')).at(-1)).toEqual([true]);
  expect(wrapper.text()).toContain(t('automations.editor.unsaved'));
});

it('groups dry-run, real fire and custom data behind the flask menu', async () => {
  const { wrapper } = mountEditor();
  await button(wrapper, 'automations.runMenu.label').trigger('click');
  await nextTick();
  // MenuList teleports to body.
  const items = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')];
  const labels = items.map((item) => item.textContent ?? '');
  expect(labels).toContain(t('automations.runMenu.test'));
  expect(labels).toContain(t('automations.runMenu.fire'));
  expect(labels).toContain(t('automations.runMenu.custom'));
  const dryRun = defined(items.find((item) => item.textContent === t('automations.runMenu.test')));
  dryRun.click();
  await nextTick();
  expect(wrapper.emitted('test')).toHaveLength(1);
});

it('filters the action list without changing selection on save', async () => {
  const { wrapper } = mountEditor();
  await wrapper.get('input[placeholder="' + t('automations.editor.name') + '"]').setValue('Renamed');
  const search = wrapper.get<HTMLInputElement>('input[type="search"]');
  await search.setValue('second');
  expect(wrapper.findAll('[data-action-id]').map((row) => row.attributes('data-action-id'))).toEqual(['second']);
  await button(wrapper, 'automations.editor.save').trigger('click');
  expect(defined(defined(wrapper.emitted<[LiveEvent]>('save'))[0])[0].actionIds).toEqual(['first', 'second']);
  await search.setValue('nothing matches');
  expect(wrapper.findAll('[data-action-id]')).toHaveLength(0);
  expect(wrapper.text()).toContain(t('automations.event.noMatchingActions'));
});

it('keeps the enable switch in the General section header and mutes an inactive editor', async () => {
  const event: LiveEvent = { ...createEvent('Original'), enabled: true, trigger: EVENT_KIND.tiktokChat };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  const input = wrapper.get<HTMLInputElement>('input[role="switch"]');
  expect(input.element.closest('.base-section__actions')).not.toBeNull();
  expect(input.element.closest('.base-section__header')?.textContent).toContain(t('automations.event.general'));
  expect(wrapper.get('.event-editor__columns').classes()).not.toContain('event-editor__columns--inactive');
  await input.setValue(false);
  expect(wrapper.text()).toContain(t('automations.editor.disabled'));
  expect(wrapper.get('.event-editor__columns').classes()).toContain('event-editor__columns--inactive');
});

it('removes a condition through the row action menu', async () => {
  const filters: EventFilter[] = [
    { path: 'event.data.text', operator: 'starts-with', value: '!play' },
    { path: 'event.data.text', operator: 'contains', value: 'vip' },
  ];
  const event: LiveEvent = { ...createEvent('Original'), enabled: true, trigger: EVENT_KIND.tiktokChat, filters };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  await button(wrapper, 'automations.conditions.actions').trigger('click');
  await nextTick();
  // MenuList teleports to body.
  const items = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')]
    .filter((item) => item.textContent === t('automations.conditions.remove'));
  expect(items).toHaveLength(1);
  defined(items[0]).click();
  await nextTick();
  const changed = defined(defined(wrapper.emitted<[LiveEvent]>('change')).at(-1))[0];
  expect(changed.filters).toEqual([filters[1]]);
});

it('edits capture aliases in their own tab', async () => {
  const filters: EventFilter[] = [
    { path: 'event.data.text', operator: 'starts-with', value: '!play' },
    { path: 'event.data.text', operator: 'starts-with', value: '/play' },
  ];
  const event: LiveEvent = { ...createEvent('Original'), enabled: true, trigger: EVENT_KIND.tiktokChat, filters };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  const aliasLabel = t('automations.conditions.alias');
  const aliasInputs = () => wrapper.findAll('input').filter((item) => item.attributes('aria-label') === aliasLabel);
  expect(aliasInputs()).toHaveLength(0);
  const capturesToggle = defined(wrapper.findAll('button')
    .find((item) => item.attributes('aria-label') === t('automations.conditions.captures')));
  await capturesToggle.trigger('click');
  await nextTick();
  expect(aliasInputs()).toHaveLength(2);
  expect(wrapper.text()).toContain('1. event.data.text');
  const writeText = vi.fn();
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
  await defined(aliasInputs()[0]).setValue('commandPrefix');
  const changed = defined(defined(wrapper.emitted<[LiveEvent]>('change')).at(-1))[0];
  expect(changed.filters[0]?.as).toBe('commandPrefix');
  await defined(wrapper.findAll('button')
    .find((item) => item.attributes('aria-label') === t('common.copy')))
    .trigger('click');
  expect(writeText).toHaveBeenCalledWith('{{ match.commandPrefix }}');
});

it('falls back to execCommand when the clipboard API rejects', async () => {
  const writeText = vi.fn().mockRejectedValue(new Error('denied'));
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
  const execCommand = vi.fn().mockReturnValue(true);
  Object.defineProperty(document, 'execCommand', { value: execCommand, configurable: true });
  const event: LiveEvent = {
    ...createEvent('Original'),
    enabled: true,
    trigger: EVENT_KIND.tiktokChat,
    filters: [{ path: 'event.data.text', operator: 'starts-with', value: '!play', as: 'prefix' }],
  };
  const wrapper = mountWithPlugins(EventEditor, { attachTo: document.body, props: {
    event, baseline: event, actions: [], eventTypes: [], gifts: [], viewers: [], testRuns: [],
  } });
  await defined(wrapper.findAll('button')
    .find((item) => item.attributes('aria-label') === t('automations.conditions.captures')))
    .trigger('click');
  await nextTick();
  await defined(wrapper.findAll('button')
    .find((item) => item.attributes('aria-label') === t('common.copy')))
    .trigger('click');
  expect(execCommand).toHaveBeenCalledWith('copy');
  await nextTick();
  expect(wrapper.findAll('button').some(
    (item) => item.attributes('aria-label') === t('common.copied'),
  )).toBe(true);
});
