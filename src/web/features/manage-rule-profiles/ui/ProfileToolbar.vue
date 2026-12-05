<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, shallowRef, useId, useTemplateRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { DEFAULT_PROFILE_ID, type ProfilePack } from '@/entities/rule-template/lib/rule-profiles.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseConfirmDialog from '@/shared/ui/dialog/BaseConfirmDialog.vue';
import BaseDialog from '@/shared/ui/dialog/BaseDialog.vue';
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import BaseContextMenu from '@/shared/ui/menu/BaseContextMenu.vue';
import type { MenuAction, MenuEntry } from '@/shared/ui/menu/menu-types.ts';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconDownload from '@/shared/ui/icon/icons/IconDownload.vue';
import IconMoreVertical from '@/shared/ui/icon/icons/IconMoreVertical.vue';
import IconPencil from '@/shared/ui/icon/icons/IconPencil.vue';
import IconPlus from '@/shared/ui/icon/icons/IconPlus.vue';
import IconSearch from '@/shared/ui/icon/icons/IconSearch.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import IconUpload from '@/shared/ui/icon/icons/IconUpload.vue';
import IconUser from '@/shared/ui/icon/icons/IconUser.vue';
import IconPlay from '@/shared/ui/icon/icons/IconPlay.vue';
import IconZap from '@/shared/ui/icon/icons/IconZap.vue';
import { vTooltip } from '@/shared/ui/tooltip/v-tooltip.ts';
import { useAnchoredPosition } from '@/shared/lib/use-anchored-position.ts';
import { useOutsidePointer } from '@/shared/lib/use-outside-pointer.ts';
import { useMediaQuery } from '@/shared/lib/media-query.ts';
import type { AnchorTarget } from '@/shared/lib/anchored-position.ts';

interface NamedRecord {
  id: string;
  name: string;
}

const props = defineProps<{
  packs: readonly ProfilePack[];
  activeId: string;
  disabled?: boolean;
  /** Every stored record, so a profile's hover detail can name its members. */
  records?: { events: readonly NamedRecord[]; actions: readonly NamedRecord[] };
}>();

const emit = defineEmits<{
  switch: [id: string];
  create: [name: string];
  delete: [id: string];
  rename: [id: string, name: string];
  duplicate: [id: string];
  export: [id: string];
  import: [];
}>();

const { t } = useI18n();
const id = useId();
const trigger = useTemplateRef<HTMLElement>('trigger');
const panel = useTemplateRef<HTMLElement>('panel');
const search = useTemplateRef<{ focus: () => void }>('search');
const open = ref(false);
const query = ref('');
const createOpen = ref(false);
const deleteOpen = ref(false);
const deleteTarget = shallowRef<ProfilePack | null>(null);
const renameOpen = ref(false);
const renameTarget = shallowRef<ProfilePack | null>(null);
const renameName = ref('');
const name = ref('');

const packName = (pack: ProfilePack): string => (pack.id === DEFAULT_PROFILE_ID ? t('automations.profile.default') : pack.name);
const packCounts = (pack: ProfilePack): string =>
  t('automations.profile.counts', { events: pack.eventIds.length, actions: pack.actionIds.length });
const active = computed(() => props.packs.find((pack) => pack.id === props.activeId) ?? null);
const recordNames = computed(() => {
  const names = new Map<string, string>();
  for (const record of props.records?.events ?? []) names.set(`event:${record.id}`, record.name);
  for (const record of props.records?.actions ?? []) names.set(`action:${record.id}`, record.name);
  return names;
});
const MEMBER_PREVIEW = 6;
function memberList(ids: readonly string[], kind: 'event' | 'action'): { names: string[]; rest: number } {
  const names = ids.map((recordId) => recordNames.value.get(`${kind}:${recordId}`) ?? recordId);
  return { names: names.slice(0, MEMBER_PREVIEW), rest: Math.max(0, names.length - MEMBER_PREVIEW) };
}
function memberNames(ids: readonly string[], kind: 'event' | 'action'): string {
  const list = memberList(ids, kind);
  const shown = list.names.join(', ');
  return list.rest > 0 ? `${shown} ${t('automations.profile.moreMembers', { count: list.rest })}` : shown;
}
function packDetail(pack: ProfilePack): string {
  if (!props.records) return packCounts(pack);
  const parts = [packCounts(pack)];
  if (pack.eventIds.length) parts.push(`${t('automations.library.events')}: ${memberNames(pack.eventIds, 'event')}`);
  if (pack.actionIds.length) parts.push(`${t('automations.library.actions')}: ${memberNames(pack.actionIds, 'action')}`);
  return parts.join(' · ');
}
const filteredPacks = computed(() => {
  const needle = query.value.trim().toLowerCase();
  if (!needle) return props.packs;
  return props.packs.filter(
    (pack) => packName(pack).toLowerCase().includes(needle) || pack.id.toLowerCase().includes(needle),
  );
});

const { style } = useAnchoredPosition(trigger, panel, open, { offset: 4 });
// The row context menu teleports to <body>, so it is never inside the panel
// in DOM terms — but it is logically part of it. Treating its press as an
// outside interaction destroyed the menu before its click could activate,
// so a press inside any open menu popup does not dismiss the panel.
useOutsidePointer([trigger, panel], open, (event) => {
  if (event.target instanceof Element && event.target.closest('[data-menu-root]')) return;
  close(false);
});

function close(restoreFocus = true): void {
  if (!open.value) return;
  open.value = false;
  cancelPeek();
  if (restoreFocus) trigger.value?.focus();
}

function toggle(): void {
  if (props.disabled) return;
  if (open.value) close(false);
  else open.value = true;
}

function onDocumentKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') close(true);
}

watch(open, (isOpen) => {
  if (isOpen) {
    document.addEventListener('keydown', onDocumentKeydown);
    void nextTick(() => search.value?.focus());
  } else {
    document.removeEventListener('keydown', onDocumentKeydown);
    query.value = '';
    cancelPeek();
  }
});
onBeforeUnmount(() => {
  document.removeEventListener('keydown', onDocumentKeydown);
  cancelPeek();
});

function choose(pack: ProfilePack): void {
  if (props.disabled) return;
  close(true);
  if (pack.id !== props.activeId) emit('switch', pack.id);
}

function runAction(action: 'import' | 'create'): void {
  if (props.disabled) return;
  close(false);
  if (action === 'import') emit('import');
  else {
    name.value = '';
    createOpen.value = true;
  }
}

function create(): void {
  if (props.disabled) return;
  const value = name.value.trim();
  if (!value) return;
  createOpen.value = false;
  emit('create', value);
}

function confirmDelete(): void {
  if (props.disabled) return;
  deleteOpen.value = false;
  if (deleteTarget.value) emit('delete', deleteTarget.value.id);
  deleteTarget.value = null;
}

const deleteMessage = computed(() => {
  const target = deleteTarget.value;
  if (!target) return '';
  return t('automations.profile.deleteMessage', {
    name: packName(target),
    events: target.eventIds.length,
    actions: target.actionIds.length,
  });
});

// One context menu per list serves right-click, Shift+F10, touch long-press
// and the per-row kebab. The triggering row is read from the event target.
const menuTarget = shallowRef<ProfilePack | null>(null);
const rowMenu = computed<MenuEntry[]>(() => {
  const locked = !menuTarget.value || menuTarget.value.id === DEFAULT_PROFILE_ID;
  return [
    { id: 'export', label: t('automations.profile.export'), icon: IconDownload, disabled: !menuTarget.value },
    { id: 'duplicate', label: t('automations.profile.duplicate'), icon: IconCopy, disabled: !menuTarget.value },
    { id: 'rename', label: t('automations.profile.rename'), icon: IconPencil, disabled: locked },
    { id: 'delete', label: t('automations.profile.delete'), icon: IconTrash, disabled: locked },
  ];
});
function onContextOpen(event: MouseEvent | KeyboardEvent): void {
  const origin = event.target;
  const row = origin instanceof HTMLElement ? origin.closest('[data-profile-id]') : null;
  const packId = row?.getAttribute('data-profile-id');
  menuTarget.value = props.packs.find((pack) => pack.id === packId) ?? null;
}
function onKebab(pack: ProfilePack, event: MouseEvent): void {
  menuTarget.value = pack;
  const button = event.currentTarget;
  if (!(button instanceof HTMLElement)) return;
  const rect = button.getBoundingClientRect();
  button.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: rect.right, clientY: rect.bottom }));
}
function onMenuAction(action: MenuAction): void {
  const target = menuTarget.value;
  menuTarget.value = null;
  if (!target || props.disabled) return;
  close(false);
  if (action.id === 'export') emit('export', target.id);
  else if (action.id === 'duplicate') emit('duplicate', target.id);
  else if (action.id === 'rename') {
    renameTarget.value = target;
    renameName.value = packName(target);
    renameOpen.value = true;
  } else if (action.id === 'delete') {
    deleteTarget.value = target;
    deleteOpen.value = true;
  }
}

function confirmRename(): void {
  if (props.disabled) return;
  const value = renameName.value.trim();
  if (!value) return;
  renameOpen.value = false;
  if (renameTarget.value) emit('rename', renameTarget.value.id, value);
  renameTarget.value = null;
}

// Hovering a row with a fine pointer opens a small preview card listing the
// members the profile holds. Touch users get the same information by opening
// the profile, so the card stays a mouse convenience.
const finePointer = useMediaQuery('(pointer: fine)');
const PEEK_DELAY_MS = 450;
const peeked = shallowRef<ProfilePack | null>(null);
const peekAnchor = shallowRef<AnchorTarget | null>(null);
const peekElement = useTemplateRef<HTMLElement>('peek');
const peekVisible = computed(() => peeked.value !== null);
const { style: peekStyle } = useAnchoredPosition(peekAnchor, peekElement, peekVisible, { placement: 'right-start', offset: 8 });
let peekTimer: ReturnType<typeof setTimeout> | null = null;

function cancelPeek(): void {
  if (peekTimer !== null) clearTimeout(peekTimer);
  peekTimer = null;
  peeked.value = null;
  peekAnchor.value = null;
}

function schedulePeek(pack: ProfilePack, event: PointerEvent): void {
  cancelPeek();
  if (!finePointer.value || props.disabled) return;
  const row = event.currentTarget;
  if (!(row instanceof HTMLElement)) return;
  peekTimer = setTimeout(() => {
    peekTimer = null;
    peeked.value = pack;
    peekAnchor.value = row;
  }, PEEK_DELAY_MS);
}

const peekMembers = computed(() => {
  const pack = peeked.value;
  return {
    events: memberList(pack?.eventIds ?? [], 'event'),
    actions: memberList(pack?.actionIds ?? [], 'action'),
  };
});
</script>

<template>
  <div class="profile-toolbar">
    <button
      ref="trigger"
      class="profile-toolbar__trigger"
      type="button"
      :disabled="disabled"
      aria-haspopup="dialog"
      :aria-expanded="open"
      :aria-controls="open ? `${id}-panel` : undefined"
      @click="toggle"
    >
      <IconUser class="profile-toolbar__icon" />
      <span class="profile-toolbar__trigger-copy">
        <span class="profile-toolbar__trigger-label">{{ t('automations.profile.label') }}</span>
        <span class="profile-toolbar__trigger-name">{{ active ? packName(active) : t('automations.profile.label') }}</span>
        <span
          v-if="active"
          class="profile-toolbar__stats"
          role="group"
          :aria-label="packCounts(active)"
          v-tooltip="packDetail(active)"
        >
          <span class="profile-toolbar__stat"><IconZap :size="12" /><span>{{ active.eventIds.length }}</span></span>
          <span class="profile-toolbar__stat"><IconPlay :size="12" /><span>{{ active.actionIds.length }}</span></span>
        </span>
      </span>
      <IconChevronDown class="profile-toolbar__chevron" />
    </button>
    <Teleport to="body">
      <div
        v-if="open"
        :id="`${id}-panel`"
        ref="panel"
        class="profile-panel"
        role="dialog"
        :aria-label="t('automations.profile.available')"
        :style="style"
        @keydown.escape.stop="close(true)"
      >
        <header class="profile-panel__header">
          <span class="profile-panel__title">{{ t('automations.profile.available') }}</span>
          <span class="profile-panel__total">{{ t('automations.profile.profileCount', { count: packs.length }, packs.length) }}</span>
        </header>
        <BaseTextField
          ref="search"
          v-model="query"
          class="profile-panel__search"
          type="search"
          size="sm"
          :placeholder="t('automations.profile.search')"
          :aria-label="t('automations.profile.search')"
        >
          <template #prefix>
            <IconSearch :size="14" />
          </template>
        </BaseTextField>
        <BaseContextMenu
          :items="rowMenu"
          :disabled="disabled"
          @open="onContextOpen"
          @select="onMenuAction"
        >
          <ul
            class="profile-panel__list"
            role="listbox"
            :aria-label="t('automations.profile.available')"
          >
            <li
              v-for="pack in filteredPacks"
              :key="pack.id"
              class="profile-panel__option"
              :class="{ 'profile-panel__option--active': pack.id === activeId }"
              role="option"
              :aria-selected="pack.id === activeId"
              :data-profile-id="pack.id"
              @click="choose(pack)"
              @pointerenter="schedulePeek(pack, $event)"
              @pointerleave="cancelPeek"
              @pointerdown="cancelPeek"
            >
              <span class="profile-panel__option-name">{{ packName(pack) }}</span>
              <span class="profile-panel__option-meta">
                <span
                  class="profile-panel__stats"
                  role="group"
                  :aria-label="packCounts(pack)"
                >
                  <span class="profile-panel__stat"><IconZap :size="12" /><span>{{ pack.eventIds.length }}</span></span>
                  <span class="profile-panel__stat"><IconPlay :size="12" /><span>{{ pack.actionIds.length }}</span></span>
                </span>
                <button
                  class="profile-panel__kebab"
                  type="button"
                  :aria-label="t('automations.library.rowActions', { name: packName(pack) })"
                  aria-haspopup="menu"
                  @click.stop="onKebab(pack, $event)"
                >
                  <IconMoreVertical :size="14" />
                </button>
              </span>
            </li>
            <li
              v-if="!filteredPacks.length"
              class="profile-panel__empty"
              role="presentation"
            >
              {{ t('automations.profile.noMatches', { query: query.trim() }) }}
            </li>
          </ul>
        </BaseContextMenu>
        <footer class="profile-panel__footer">
          <button
            class="profile-panel__action profile-panel__action--footer"
            type="button"
            :disabled="disabled"
            @click="runAction('import')"
          >
            <IconUpload />
            <span>{{ t('automations.profile.import') }}</span>
          </button>
          <button
            class="profile-panel__action profile-panel__action--footer profile-panel__action--create"
            type="button"
            :disabled="disabled"
            @click="runAction('create')"
          >
            <IconPlus />
            <span>{{ t('automations.profile.create') }}</span>
          </button>
        </footer>
      </div>
      <div
        v-if="peeked"
        ref="peek"
        class="profile-peek"
        role="tooltip"
        :style="peekStyle"
      >
        <header class="profile-peek__header">
          <span class="profile-peek__name">{{ packName(peeked) }}</span>
          <span
            class="profile-peek__stats"
            role="group"
            :aria-label="packCounts(peeked)"
          >
            <span class="profile-peek__stat"><IconZap :size="12" /><span>{{ peeked.eventIds.length }}</span></span>
            <span class="profile-peek__stat"><IconPlay :size="12" /><span>{{ peeked.actionIds.length }}</span></span>
          </span>
        </header>
        <section
          v-if="peeked.eventIds.length"
          class="profile-peek__section"
        >
          <span class="profile-peek__kind"><IconZap :size="12" />{{ t('automations.library.events') }}</span>
          <ul class="profile-peek__members">
            <li
              v-for="(member, index) in peekMembers.events.names"
              :key="index"
            >
              {{ member }}
            </li>
            <li
              v-if="peekMembers.events.rest"
              class="profile-peek__more"
            >
              {{ t('automations.profile.moreMembers', { count: peekMembers.events.rest }) }}
            </li>
          </ul>
        </section>
        <section
          v-if="peeked.actionIds.length"
          class="profile-peek__section"
        >
          <span class="profile-peek__kind"><IconPlay :size="12" />{{ t('automations.library.actions') }}</span>
          <ul class="profile-peek__members">
            <li
              v-for="(member, index) in peekMembers.actions.names"
              :key="index"
            >
              {{ member }}
            </li>
            <li
              v-if="peekMembers.actions.rest"
              class="profile-peek__more"
            >
              {{ t('automations.profile.moreMembers', { count: peekMembers.actions.rest }) }}
            </li>
          </ul>
        </section>
        <p
          v-if="!peeked.eventIds.length && !peeked.actionIds.length"
          class="profile-peek__empty"
        >
          {{ t('automations.profile.emptyMembers') }}
        </p>
      </div>
    </Teleport>
    <BaseDialog
      v-model:open="createOpen"
      :title="t('automations.profile.createTitle')"
      :width="400"
    >
      <form @submit.prevent="create">
        <BaseFormGrid>
          <BaseFormRow
            :for="`${id}-name`"
            :label="t('automations.profile.createName')"
          >
            <BaseTextField
              :id="`${id}-name`"
              v-model="name"
              maxlength="80"
            />
          </BaseFormRow>
        </BaseFormGrid>
      </form>
      <template #footer>
        <BaseButton
          variant="primary"
          :disabled="disabled || !name.trim()"
          @click="create"
        >
          {{ t('automations.profile.createConfirm') }}
        </BaseButton>
        <BaseButton @click="createOpen = false">
          {{ t('common.cancel') }}
        </BaseButton>
      </template>
    </BaseDialog>
    <BaseDialog
      v-model:open="renameOpen"
      :title="t('automations.profile.renameTitle')"
      :width="400"
    >
      <form @submit.prevent="confirmRename">
        <BaseFormGrid>
          <BaseFormRow
            :for="`${id}-rename`"
            :label="t('automations.profile.createName')"
          >
            <BaseTextField
              :id="`${id}-rename`"
              v-model="renameName"
              maxlength="80"
            />
          </BaseFormRow>
        </BaseFormGrid>
      </form>
      <template #footer>
        <BaseButton
          variant="primary"
          :disabled="disabled || !renameName.trim()"
          @click="confirmRename"
        >
          {{ t('automations.profile.renameConfirm') }}
        </BaseButton>
        <BaseButton @click="renameOpen = false">
          {{ t('common.cancel') }}
        </BaseButton>
      </template>
    </BaseDialog>
    <BaseConfirmDialog
      v-model:open="deleteOpen"
      :title="t('automations.profile.deleteTitle')"
      :message="deleteMessage"
      :confirm-label="t('automations.profile.deleteConfirm')"
      danger
      @confirm="confirmDelete"
    />
  </div>
</template>
