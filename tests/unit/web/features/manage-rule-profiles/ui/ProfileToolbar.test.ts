import { translator } from '@/shared/i18n/test-message.ts';
import { enableAutoUnmount, flushPromises, type VueWrapper } from '@vue/test-utils';
import { afterEach, expect, test, vi } from 'vitest';
import { nextTick } from 'vue';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import { mediaQueryList } from '../../../../support/media-query.ts';
import type { ProfilePack } from '@/entities/rule-template/lib/rule-profiles.ts';
import ProfileToolbar from '../../../../../../src/web/features/manage-rule-profiles/ui/ProfileToolbar.vue';
import { defined } from '../../../../../shared/index.ts';

const t = translator();

enableAutoUnmount(afterEach);
afterEach(() => vi.unstubAllGlobals());

const packs: ProfilePack[] = [
  { id: 'default', name: '', description: '', eventIds: ['e1', 'e2'], actionIds: ['a1'] },
  { id: 'shows', name: 'Shows', description: '', eventIds: ['e2'], actionIds: ['a1'] },
  { id: 'minecraft', name: 'Minecraft gifts', description: '', eventIds: [], actionIds: [] },
];

const records = {
  events: [
    { id: 'e1', name: 'Big gifts' },
    { id: 'e2', name: 'Chat hello' },
  ],
  actions: [{ id: 'a1', name: 'Log gift' }],
};

function mount(activeId = 'default') {
  return mountWithPlugins(ProfileToolbar, { props: { packs, activeId, records }, attachTo: document.body });
}

function panel(): HTMLElement {
  return defined(document.querySelector<HTMLElement>('.profile-panel'), 'profile panel');
}

async function openPanel(wrapper: VueWrapper): Promise<void> {
  await wrapper.get('.profile-toolbar__trigger').trigger('click');
  await nextTick();
}

function panelButton(label: string): HTMLButtonElement {
  return defined(
    Array.from(panel().querySelectorAll<HTMLButtonElement>('button')).find((button) => button.textContent?.trim() === label),
    `panel button ${label}`,
  );
}

function option(label: string): HTMLElement {
  return defined(
    Array.from(panel().querySelectorAll<HTMLElement>('[role="option"]')).find((entry) => entry.textContent?.includes(label)),
    `profile option ${label}`,
  );
}

function menuItem(label: string): HTMLElement {
  return defined(
    Array.from(document.querySelectorAll<HTMLElement>('.menu-list [role="menuitem"]')).find((entry) => entry.textContent?.includes(label)),
    `menu item ${label}`,
  );
}

function dialogButton(wrapper: VueWrapper, label: string): HTMLButtonElement {
  return defined(
    wrapper.findAll('button').find((button) => button.text() === label),
    `dialog button ${label}`,
  ).element;
}

function contextMenuOnRow(label: string): MouseEvent {
  const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true });
  option(label).dispatchEvent(event);
  return event;
}

test('lists profiles with the active one marked, filters by search and switches on selection', async () => {
  const wrapper = mount('default');
  const trigger = wrapper.get('.profile-toolbar__trigger');
  expect(trigger.text()).toContain(t('automations.profile.label'));
  expect(trigger.text()).toContain(t('automations.profile.default'));
  expect(trigger.findAll('.profile-toolbar__stat').map((stat) => stat.text())).toEqual(['2', '1']);

  await openPanel(wrapper);
  expect(panel().querySelectorAll('[role="option"]')).toHaveLength(3);
  const activeOption = defined(panel().querySelector<HTMLElement>('[role="option"][aria-selected="true"]'), 'active option');
  expect(activeOption.classList.contains('profile-panel__option--active')).toBe(true);
  expect(option('Shows').classList.contains('profile-panel__option--active')).toBe(false);

  const search = defined(panel().querySelector<HTMLInputElement>('input[type="search"]'), 'profile search');
  search.value = 'mine';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  await nextTick();
  expect(panel().querySelectorAll('[role="option"]')).toHaveLength(1);
  const minecraft = option('Minecraft gifts');
  expect(Array.from(minecraft.querySelectorAll('.profile-panel__stat')).map((stat) => stat.textContent)).toEqual(['0', '0']);
  expect(minecraft.querySelector('.profile-panel__stats')?.getAttribute('aria-label'))
    .toBe(t('automations.profile.counts', { events: 0, actions: 0 }));
  search.value = '';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  await nextTick();
  expect(panel().querySelectorAll('[role="option"]')).toHaveLength(3);

  option('Shows').click();
  await nextTick();
  expect(wrapper.emitted('switch')).toEqual([['shows']]);
  expect(document.querySelector('.profile-panel')).toBeNull();
});

test('routes the panel actions for import and create', async () => {
  const wrapper = mount('shows');

  await openPanel(wrapper);
  panelButton(t('automations.profile.import')).click();
  await nextTick();
  expect(wrapper.emitted('import')).toHaveLength(1);

  await openPanel(wrapper);
  panelButton(t('automations.profile.create')).click();
  await flushPromises();
  expect(wrapper.find('dialog[open]').exists()).toBe(true);
  await wrapper.get('input[maxlength="80"]').setValue('  Stream pack  ');
  dialogButton(wrapper, t('automations.profile.createConfirm')).click();
  await nextTick();
  expect(wrapper.emitted('create')).toEqual([['Stream pack']]);
});

test('exports and deletes the targeted profile from its context menu', async () => {
  const wrapper = mount('default');

  // A right-click on any row opens the menu for that profile, active or not.
  await openPanel(wrapper);
  contextMenuOnRow('Shows');
  await nextTick();
  menuItem(t('automations.profile.export')).click();
  await nextTick();
  expect(wrapper.emitted('export')).toEqual([['shows']]);
  expect(document.querySelector('.profile-panel')).toBeNull();

  // The kebab button opens the same menu, and delete stays behind confirmation.
  await openPanel(wrapper);
  const kebab = defined(
    Array.from(option('Shows').querySelectorAll<HTMLButtonElement>('button')).find((button) => button.getAttribute('aria-haspopup') === 'menu'),
    'shows kebab',
  );
  kebab.click();
  await nextTick();
  menuItem(t('automations.profile.delete')).click();
  await flushPromises();
  expect(wrapper.find('dialog[open]').exists()).toBe(true);
  dialogButton(wrapper, t('automations.profile.deleteConfirm')).click();
  await nextTick();
  expect(wrapper.emitted('delete')).toEqual([['shows']]);
});

test('keeps the panel open when a menu item is pressed, so the click activates the action', async () => {
  const wrapper = mount('default');

  await openPanel(wrapper);
  contextMenuOnRow('Shows');
  await nextTick();

  // A real click presses first: the menu teleports to <body> and the panel
  // must not read that press as an outside interaction, or the menu is
  // destroyed before the click can activate anything.
  const item = menuItem(t('automations.profile.export'));
  item.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  await nextTick();
  expect(document.querySelector('.profile-panel')).not.toBeNull();
  expect(document.querySelector('.menu-list')).not.toBeNull();

  item.click();
  await nextTick();
  expect(wrapper.emitted('export')).toEqual([['shows']]);
  expect(document.querySelector('.profile-panel')).toBeNull();
});

test('locks rename and delete in the context menu of the default profile', async () => {
  const wrapper = mount('default');

  await openPanel(wrapper);
  contextMenuOnRow(t('automations.profile.default'));
  await nextTick();
  // Exporting or duplicating the fallback profile is valid; it cannot be
  // renamed or deleted because it is not a stored pack.
  expect(menuItem(t('automations.profile.export')).getAttribute('aria-disabled')).toBeNull();
  expect(menuItem(t('automations.profile.duplicate')).getAttribute('aria-disabled')).toBeNull();
  expect(menuItem(t('automations.profile.rename')).getAttribute('aria-disabled')).toBe('true');
  expect(menuItem(t('automations.profile.delete')).getAttribute('aria-disabled')).toBe('true');
});

test('renames and duplicates the targeted profile from its context menu', async () => {
  const wrapper = mount('default');

  // Duplicate fires directly with the profile id: no extra confirmation.
  await openPanel(wrapper);
  contextMenuOnRow('Shows');
  await nextTick();
  menuItem(t('automations.profile.duplicate')).click();
  await nextTick();
  expect(wrapper.emitted('duplicate')).toEqual([['shows']]);

  // Rename asks for the new name first, prefilled with the current one.
  await openPanel(wrapper);
  contextMenuOnRow('Shows');
  await nextTick();
  menuItem(t('automations.profile.rename')).click();
  await flushPromises();
  expect(wrapper.find('dialog[open]').exists()).toBe(true);
  const field = wrapper.get<HTMLInputElement>('dialog[open] input[maxlength="80"]');
  expect(field.element.value).toBe('Shows');
  await wrapper.get('dialog[open] input[maxlength="80"]').setValue('  Shows prime  ');
  dialogButton(wrapper, t('automations.profile.renameConfirm')).click();
  await nextTick();
  expect(wrapper.emitted('rename')).toEqual([['shows', 'Shows prime']]);
});

test('previews the members a profile contains on hover', async () => {
  vi.stubGlobal('matchMedia', (query: string) => mediaQueryList(true, query));
  mount('default');
  const trigger = defined(document.querySelector<HTMLButtonElement>('.profile-toolbar__trigger'), 'profile trigger');
  trigger.click();
  await nextTick();

  vi.useFakeTimers();
  try {
    const shows = option('Shows');
    shows.dispatchEvent(new Event('pointerenter'));
    vi.advanceTimersByTime(500);
    await nextTick();
    const peek = defined(document.querySelector<HTMLElement>('.profile-peek'), 'profile peek');
    expect(peek.textContent).toContain('Shows');
    expect(peek.textContent).toContain('Chat hello');
    expect(peek.textContent).toContain('Log gift');
    expect(peek.textContent).toContain(t('automations.library.events'));
    expect(peek.textContent).toContain(t('automations.library.actions'));

    shows.dispatchEvent(new Event('pointerleave'));
    await nextTick();
    expect(document.querySelector('.profile-peek')).toBeNull();

    // An empty profile says so instead of listing sections.
    const minecraft = option('Minecraft gifts');
    minecraft.dispatchEvent(new Event('pointerenter'));
    vi.advanceTimersByTime(500);
    await nextTick();
    expect(defined(document.querySelector<HTMLElement>('.profile-peek'), 'empty peek').textContent)
      .toContain(t('automations.profile.emptyMembers'));
    minecraft.dispatchEvent(new Event('pointerleave'));
  } finally {
    vi.useRealTimers();
  }
});
