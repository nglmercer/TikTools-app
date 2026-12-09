<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { gatewayTone, widgetKinds, type WidgetKind } from '@/entities/overlay/lib/overlay-host.ts';
import { templateHasScript, useOverlaysStore, type WidgetDocument } from '@/entities/overlay/model/overlays-store.ts';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import GuideButton from '@/features/guided-help/ui/GuideButton.vue';
import EditorWorkspace from '@/shared/ui/editor/EditorWorkspace.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseConfirmDialog from '@/shared/ui/dialog/BaseConfirmDialog.vue';
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import TemplatePreview from './TemplatePreview.vue';
import CodeEditor from './CodeEditor.vue';
import IconLink from '@/shared/ui/icon/icons/IconLink.vue';
import IconPlus from '@/shared/ui/icon/icons/IconPlus.vue';
import IconRefresh from '@/shared/ui/icon/icons/IconRefresh.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseContextMenu from '@/shared/ui/menu/BaseContextMenu.vue';
import type { MenuAction, MenuEntry } from '@/shared/ui/menu/menu-types.ts';

const { t } = useI18n();
const capabilities = useCapabilityStore();
const store = useOverlaysStore();
const { status, refreshing, documents, documentsError, diagnostics, saving, saveError, savedTick } = storeToRefs(store);

const draft = ref<WidgetDocument | null>(null);
const snapshot = ref('');
const selectedId = ref<string | null>(null);
const newKind = ref<WidgetKind>('gift');
const confirmOpen = ref(false);
const pendingAction = ref<{ type: 'open'; id: string } | { type: 'create' } | { type: 'delete'; id?: string } | null>(null);
const copied = ref(false);
const textArea = ref<InstanceType<typeof CodeEditor> | null>(null);

function serialize(doc: WidgetDocument | null): string {
  if (!doc) return '';
  return JSON.stringify({ title: doc.title, behavior: doc.behavior, template: doc.template });
}

const dirty = computed(() => serialize(draft.value) !== snapshot.value);
const firstDiagnosticMark = computed(() => {
  const first = diagnostics.value[0];
  return first?.line ? { line: first.line, column: first.column ?? 1 } : null;
});
const behavior = computed<Record<string, unknown>>(() => draft.value?.behavior ?? {});
const behaviorType = computed(() => String(behavior.value.type ?? ''));

const tone = computed(() => gatewayTone(status.value?.state ?? null));
const gatewayText = computed(() => {
  const current = status.value;
  if (!current) return t('overlays.gateway.states.checking');
  return t(`overlays.gateway.states.${current.state}`, { port: current.port });
});
const gatewayHint = computed(() => store.statusError ?? status.value?.error ?? null);

const kindOptions = computed(() => widgetKinds.map((kind) => ({ value: kind, label: t(`overlays.kinds.${kind}.name`) })));

const savedDocument = computed(() => store.current);

/** The draft carries a `<script setup>` block (live while typing). */
const draftHasScript = computed(() => templateHasScript(draft.value?.template ?? ''));

/** The saved document is scripted: preview goes through the gateway. */
const savedHasScript = computed(() => templateHasScript(savedDocument.value?.template ?? ''));

/**
 * Gateway preview URL for scripted documents (demo mode: built-in
 * samples, no live stream). The host is loopback by construction; the
 * status RPC carries the port but no bind, so 127.0.0.1 is assumed.
 */
const gatewayPreviewUrl = computed(() => {
  const doc = savedDocument.value;
  const port = status.value?.port;
  if (!doc || !savedHasScript.value || status.value?.state !== 'ready' || !port) return '';
  return `http://127.0.0.1:${port}/widgets/cloud-overlay/#doc=${doc.id}&demo=1`;
});

/** Template props the current behavior feeds — shown as insert chips. */
const insertableProps = computed<string[]>(() => {
  switch (behaviorType.value) {
    case 'gift-combo':
      return ['name', 'username', 'avatarUrl', 'giftIconUrl', 'gift', 'count', 'diamonds'];
    case 'chat-list':
      return ['name', 'username', 'avatarUrl', 'message', 'emotes'];
    case 'leaderboard':
      return ['rows', 'degraded'];
    case 'ranking':
      return ['rows', 'total', 'paused'];
    case 'reveal':
      return ['winner'];
    default:
      return ['name', 'username', 'avatarUrl'];
  }
});

function adopt(loaded: WidgetDocument | null): void {
  draft.value = loaded ? { ...loaded, behavior: { ...loaded.behavior } } : null;
  selectedId.value = loaded?.id ?? null;
  snapshot.value = serialize(loaded);
  copied.value = false;
}

async function openDocument(id: string): Promise<void> {
  if (await store.openDocument(id)) adopt(store.current);
}

function requestOpen(id: string): void {
  if (id === selectedId.value) return;
  if (dirty.value) {
    pendingAction.value = { type: 'open', id };
    confirmOpen.value = true;
    return;
  }
  void openDocument(id);
}

async function createFromKind(): Promise<void> {
  if (dirty.value) {
    pendingAction.value = { type: 'create' };
    confirmOpen.value = true;
    return;
  }
  if (await store.createDocument(newKind.value)) adopt(store.current);
}

async function save(): Promise<void> {
  if (!draft.value) return;
  store.current = { ...draft.value, behavior: { ...draft.value.behavior } };
  if (await store.saveCurrent()) {
    draft.value = store.current ? { ...store.current, behavior: { ...store.current.behavior } } : draft.value;
    snapshot.value = serialize(draft.value);
  }
}

function requestDelete(): void {
  pendingAction.value = { type: 'delete' };
  confirmOpen.value = true;
}

async function confirmAction(): Promise<void> {
  const action = pendingAction.value;
  pendingAction.value = null;
  confirmOpen.value = false;
  if (action?.type === 'open') {
    await openDocument(action.id);
  } else if (action?.type === 'create') {
    if (await store.createDocument(newKind.value)) adopt(store.current);
  }
}

async function confirmDelete(): Promise<void> {
  const action = pendingAction.value;
  pendingAction.value = null;
  confirmOpen.value = false;
  const targetId = (action?.type === 'delete' ? action.id : undefined) ?? store.current?.id;
  if (!targetId) return;
  const wasCurrent = store.current?.id === targetId;
  if (await store.deleteDocumentById(targetId)) {
    if (wasCurrent) adopt(store.current);
  }
}

/** Title shown in the delete confirmation for the targeted document. */
const pendingDeleteName = computed(() => {
  const action = pendingAction.value;
  if (action?.type === 'delete' && action.id) {
    return documents.value.find((doc) => doc.id === action.id)?.title ?? draft.value?.title ?? '';
  }
  return draft.value?.title ?? '';
});

// One context menu for the widget list: right-click, Shift+F10, touch
// long-press. The triggering row is read from the event target.
const rowTarget = shallowRef<{ id: string } | null>(null);
const rowMenu = computed<MenuEntry[]>(() => [
  { id: 'open', label: t('overlays.documents.open') },
  { id: 'duplicate', label: t('overlays.documents.duplicate'), icon: IconCopy },
  { id: 'copy-url', label: t('overlays.source.copy'), icon: IconLink },
  { id: 'delete', label: t('overlays.documents.delete'), icon: IconTrash },
]);
function onDocContextOpen(event: MouseEvent | KeyboardEvent): void {
  const row = event.target instanceof HTMLElement ? event.target.closest('[data-row-id]') : null;
  const id = row?.getAttribute('data-row-id');
  rowTarget.value = id ? { id } : null;
}
async function onDocMenuAction(action: MenuAction): Promise<void> {
  const target = rowTarget.value;
  rowTarget.value = null;
  if (!target) return;
  if (action.id === 'open') {
    requestOpen(target.id);
  } else if (action.id === 'duplicate') {
    await store.duplicateDocumentById(target.id);
  } else if (action.id === 'copy-url') {
    const outcome = await store.copyDocumentUrlById(target.id);
    if (!outcome.ok && outcome.message) saveError.value = outcome.message;
  } else if (action.id === 'delete') {
    pendingAction.value = { type: 'delete', id: target.id };
    confirmOpen.value = true;
  }
}

function onConfirmToggle(open: boolean): void {
  if (!open) pendingAction.value = null;
}

const backupMessage = ref('');

async function backupToCloud(): Promise<void> {
  backupMessage.value = '';
  const outcome = await store.publishBackup();
  backupMessage.value = outcome.ok ? t('overlays.documents.backedUp') : outcome.message;
}

async function duplicateDocument(): Promise<void> {
  if (!draft.value) return;
  store.current = { ...draft.value, behavior: { ...draft.value.behavior } };
  if (await store.duplicateCurrent()) adopt(store.current);
}

async function copyUrl(): Promise<void> {
  copied.value = false;
  const outcome = await store.copyCurrentUrl();
  copied.value = outcome.ok;
  if (!outcome.ok && outcome.message) saveError.value = outcome.message;
}

function setTitle(value: string): void {
  if (draft.value) draft.value = { ...draft.value, title: value.slice(0, 120) };
}

function setBehaviorNumber(key: string, value: string): void {
  const parsed = Number(value);
  if (!draft.value || !Number.isFinite(parsed)) return;
  draft.value = { ...draft.value, behavior: { ...draft.value.behavior, [key]: Math.round(parsed) } };
}

function setBehaviorText(key: string, value: string): void {
  if (!draft.value) return;
  draft.value = { ...draft.value, behavior: { ...draft.value.behavior, [key]: value } };
}

function numberText(key: string): string {
  const value = behavior.value[key];
  return typeof value === 'number' ? String(value) : '';
}

function textValue(key: string): string {
  const value = behavior.value[key];
  return typeof value === 'string' ? value : '';
}

function chipLabel(prop: string): string {
  return `{{${prop}}}`;
}

function insertProp(prop: string): void {
  if (!draft.value) return;
  const snippet = `{{${prop}}}`;
  const current = draft.value.template;
  const selection = textArea.value?.selection() ?? { start: current.length, end: current.length };
  const next = current.slice(0, selection.start) + snippet + current.slice(selection.end);
  draft.value = { ...draft.value, template: next };
  void nextTick(() => {
    textArea.value?.focus();
    textArea.value?.setSelection(selection.start + snippet.length);
  });
}

watch(savedTick, () => {
  copied.value = false;
});

onMounted(async () => {
  void store.refresh();
  await store.loadDocuments();
  const first = documents.value[0];
  if (first) await openDocument(first.id);
});

onBeforeUnmount(() => {
  store.dispose();
});
</script>

<template>
  <div
    class="overlays-page flex min-h-0 min-w-0 flex-1 flex-col gap-[var(--space-4)] p-[var(--space-4)] max-[800px]:overflow-x-hidden max-[800px]:overflow-y-auto max-[800px]:p-[var(--space-3)]"
    data-guide-scope="overlays"
  >
    <EditorWorkspace
      class="overlays-page__workspace min-h-0 flex-1 max-[800px]:flex-none"
      storage-key="local-widgets"
      :sidebar-open="true"
      :center-open="true"
      :inspector-open="true"
      :sidebar-resize-label="t('overlays.editor.resizeSidebar')"
      :inspector-resize-label="t('overlays.editor.resizeInspector')"
    >
      <template #sidebar>
        <BasePanel
          class="overlays-page__list"
          :title="t('overlays.widgets')"
          flush
        >
          <div class="flex items-center gap-[var(--space-2)] p-[var(--space-3)]">
            <BaseComboBox
              v-model="newKind"
              class="min-w-0 flex-1"
              :options="kindOptions"
              :aria-label="t('overlays.documents.kind')"
            />
            <BaseButton
              size="sm"
              :disabled="saving"
              @click="createFromKind"
            >
              <template #icon>
                <IconPlus />
              </template>{{ t('overlays.documents.new') }}
            </BaseButton>
          </div>
          <p
            v-if="documentsError"
            role="alert"
            class="m-0 px-[var(--space-3)] pb-[var(--space-3)] text-[length:var(--font-size-sm)] text-[var(--color-danger-hover)]"
          >
            {{ documentsError }}
          </p>
          <BaseContextMenu
            :items="rowMenu"
            @open="onDocContextOpen"
            @select="onDocMenuAction"
          >
          <ul
            class="m-0 grid list-none gap-[2px] px-[var(--space-2)] pb-[var(--space-2)] pt-0"
            data-guide="overlay-widgets"
          >
            <li
              v-for="doc in documents"
              :key="doc.id"
              :data-row-id="doc.id"
            >
              <button
                type="button"
                class="flex min-h-[40px] w-full cursor-pointer items-center gap-[var(--space-2)] rounded-[var(--radius-sm)] border border-solid border-transparent bg-transparent px-[var(--space-3)] py-[var(--space-2)] text-left text-[var(--color-text)] [font:inherit] hover:bg-[var(--color-bg-overlay)] aria-[current=true]:border-[var(--color-border-selected)] aria-[current=true]:bg-[var(--color-bg-overlay)]"
                :aria-current="doc.id === selectedId"
                @click="requestOpen(doc.id)"
              >
                <span class="min-w-0 flex-1">
                  <span class="block truncate">{{ doc.title }}</span>
                  <span class="block truncate text-[length:var(--font-size-sm)] text-[var(--color-text-subtle)]">{{ doc.behaviorType }}<template v-if="doc.hasScript"> — {{ t('overlays.documents.scriptLocalOnly') }}</template></span>
                </span>
                <span
                  v-if="doc.id === selectedId && dirty"
                  class="text-[length:8px] text-[var(--color-warning)]"
                  aria-hidden="true"
                >●</span>
                <IconCheck
                  v-if="doc.id === selectedId"
                  class="shrink-0 text-[var(--color-accent)]"
                />
              </button>
            </li>
          </ul>
          </BaseContextMenu>
          <p
            v-if="documents.length === 0 && !documentsError"
            class="m-0 px-[var(--space-3)] pb-[var(--space-3)] text-[length:var(--font-size-sm)] text-[var(--color-text-subtle)]"
          >
            {{ t('overlays.documents.empty') }}
          </p>
        </BasePanel>
      </template>

      <template #canvas-toolbar>
        <div class="flex items-center gap-[var(--space-1)]">
          <GuideButton
            tour="overlay"
            :capabilities="capabilities"
            :task-state="() => ({ 'overlay.previewed': savedTick > 0 })"
          />
          <BaseIconButton
            class="relative after:absolute after:right-[2px] after:top-[2px] after:h-[7px] after:w-[7px] after:rounded-full after:bg-[var(--color-text-subtle)] after:content-['']"
            :class="{
              'after:bg-[var(--color-success)]': tone === 'ok',
              'after:bg-[var(--color-warning)]': tone === 'busy',
              'after:bg-[var(--color-danger)]': tone === 'error',
            }"
            data-guide="overlay-gateway"
            :label="gatewayText"
            :hint="gatewayHint || gatewayText"
            size="sm"
            :disabled="refreshing"
            @click="store.refresh()"
          >
            <IconRefresh />
          </BaseIconButton>
          <BaseButton
            size="sm"
            data-guide="overlay-url"
            :disabled="!draft || saving || dirty"
            :title="dirty ? t('overlays.documents.saveFirst') : ''"
            @click="copyUrl"
          >
            <template #icon>
              <IconLink />
            </template>{{ copied ? t('overlays.source.copied') : t('overlays.source.copy') }}
          </BaseButton>
          <span class="flex-1" />
          <span
            v-if="saveError || savedTick > 0"
            role="status"
            class="min-w-0 flex-1 truncate text-right text-[length:var(--font-size-sm)]"
            :class="saveError ? 'text-[var(--color-danger-hover)]' : 'text-[var(--color-success)]'"
          >{{ saveError || t('overlays.editor.saved') }}</span>
          <BaseButton
            size="sm"
            variant="primary"
            :disabled="!draft || saving"
            @click="save"
          >
            {{ saving ? t('overlays.editor.saving') : t('overlays.editor.save') }}
          </BaseButton>
        </div>
      </template>

      <template #canvas>
        <div
          class="flex min-h-0 flex-1 flex-col bg-[linear-gradient(45deg,var(--color-border-subtle)_25%,transparent_25%),linear-gradient(-45deg,var(--color-border-subtle)_25%,transparent_25%),linear-gradient(45deg,transparent_75%,var(--color-border-subtle)_75%),linear-gradient(-45deg,transparent_75%,var(--color-border-subtle)_75%)] [background-size:24px_24px] [background-position:0_0,0_12px,12px_-12px,-12px_0]"
          data-guide="overlay-preview"
        >
          <TemplatePreview
            v-if="savedDocument"
            :doc-id="savedDocument.id"
            :template="savedDocument.template"
            :css="savedDocument.css"
            :behavior-type="String(savedDocument.behavior.type ?? '')"
            :dirty="dirty"
            :saved-tick="savedTick"
            :scripted="savedHasScript"
            :gateway-preview-url="gatewayPreviewUrl"
          />
          <p
            v-else
            class="m-auto max-w-[320px] p-[var(--space-4)] text-center text-[length:var(--font-size-sm)] text-[var(--color-text-subtle)]"
          >
            {{ t('overlays.documents.empty') }}
          </p>
        </div>
      </template>

      <template #inspector>
        <div
          v-if="draft"
          class="flex h-full min-h-0 flex-col gap-[var(--space-4)] overflow-y-auto px-[var(--space-3)] pb-[var(--space-3)] pt-[var(--space-3)] [&_.base-form-grid]:grid-cols-[minmax(0,1fr)]"
          data-guide="overlay-design"
        >
          <BaseFormRow :label="t('overlays.documents.title')">
            <BaseTextField
              :model-value="draft.title"
              :maxlength="120"
              @update:model-value="setTitle"
            />
          </BaseFormRow>
          <p
            v-if="draftHasScript"
            class="m-0 rounded-[var(--radius-sm)] border border-[length:var(--border-width)] border-[var(--color-warning)] px-[var(--space-3)] py-[var(--space-2)] text-[length:var(--font-size-sm)] text-[var(--color-warning)]"
            role="status"
          >
            {{ t('overlays.documents.scriptLocalOnly') }}
          </p>

          <fieldset class="m-0 grid gap-[var(--space-3)] border-0 p-0">
            <legend class="mb-[var(--space-2)] text-[length:var(--font-size-sm)] font-semibold text-[var(--color-text-muted)]">
              {{ t('overlays.documents.behavior') }}: {{ behaviorType }}
            </legend>
            <BaseFormRow
              v-if="behaviorType === 'alert' || behaviorType === 'gift-combo'"
              :label="t('overlays.documents.visibleMs')"
            >
              <BaseTextField
                :model-value="numberText('visibleMs')"
                :maxlength="10"
                @update:model-value="setBehaviorNumber('visibleMs', $event)"
              />
            </BaseFormRow>
            <BaseFormRow
              v-if="behaviorType === 'gift-combo'"
              :label="t('overlays.documents.comboTimeoutMs')"
            >
              <BaseTextField
                :model-value="numberText('comboTimeoutMs')"
                :maxlength="10"
                @update:model-value="setBehaviorNumber('comboTimeoutMs', $event)"
              />
            </BaseFormRow>
            <BaseFormRow
              v-if="behaviorType === 'gift-combo'"
              :label="t('overlays.documents.minDiamonds')"
            >
              <BaseTextField
                :model-value="numberText('minDiamonds')"
                :maxlength="10"
                @update:model-value="setBehaviorNumber('minDiamonds', $event)"
              />
            </BaseFormRow>
            <BaseFormRow
              v-if="behaviorType === 'chat-list' || behaviorType === 'leaderboard'"
              :label="t('overlays.documents.limit')"
            >
              <BaseTextField
                :model-value="numberText('limit')"
                :maxlength="6"
                @update:model-value="setBehaviorNumber('limit', $event)"
              />
            </BaseFormRow>
            <BaseFormRow
              v-if="behaviorType === 'ranking' || behaviorType === 'reveal'"
              :label="t('overlays.documents.rankingId')"
            >
              <BaseTextField
                :model-value="textValue('rankingId')"
                :maxlength="128"
                @update:model-value="setBehaviorText('rankingId', $event)"
              />
            </BaseFormRow>
            <BaseFormRow
              v-if="behaviorType === 'reveal'"
              :label="t('overlays.documents.competitionId')"
            >
              <BaseTextField
                :model-value="textValue('competitionId')"
                :maxlength="128"
                @update:model-value="setBehaviorText('competitionId', $event)"
              />
            </BaseFormRow>
          </fieldset>

          <div class="grid gap-[var(--space-2)]">
            <div class="flex flex-wrap items-center gap-[var(--space-1)]">
              <span class="text-[length:var(--font-size-sm)] font-semibold text-[var(--color-text-muted)]">{{ t('overlays.documents.template') }}</span>
              <span class="flex-1" />
              <BaseButton
                v-for="prop in insertableProps"
                :key="prop"
                size="sm"
                variant="ghost"
                :label="t('overlays.documents.insertProp')"
                @click="insertProp(prop)"
              >
                {{ chipLabel(prop) }}
              </BaseButton>
            </div>
            <CodeEditor
              ref="textArea"
              :error-mark="firstDiagnosticMark"
              :model-value="draft.template"
              :rows="16"
              :aria-label="t('overlays.documents.template')"
              @update:model-value="(value: string) => { if (draft) draft = { ...draft, template: value }; }"
            />
          </div>

          <div
            v-if="diagnostics.length > 0"
            role="alert"
            class="grid gap-[var(--space-2)] rounded-[var(--radius-md)] border border-[length:var(--border-width)] border-[var(--color-danger)] px-[var(--space-3)] py-[var(--space-2)]"
          >
            <strong class="text-[length:var(--font-size-sm)] text-[var(--color-danger-hover)]">{{ t('overlays.documents.diagnostics') }}</strong>
            <ul class="m-0 grid list-none gap-1 p-0 text-[length:var(--font-size-sm)]">
              <li
                v-for="(diagnostic, index) in diagnostics"
                :key="index"
              >
                <span v-if="diagnostic.line">{{ diagnostic.line }}:{{ diagnostic.column ?? 0 }} — </span>{{ diagnostic.message }}
              </li>
            </ul>
          </div>

          <div class="grid gap-[var(--space-2)]">
            <BaseButton
              size="sm"
              :disabled="saving || dirty || draftHasScript"
              :title="draftHasScript ? t('overlays.documents.scriptNoBackup') : dirty ? t('overlays.documents.saveFirst') : ''"
              @click="backupToCloud"
            >
              {{ t('overlays.documents.backup') }}
            </BaseButton>
            <p
              v-if="backupMessage"
              role="status"
              class="m-0 text-[length:var(--font-size-sm)] text-[var(--color-text-muted)]"
            >
              {{ backupMessage }}
            </p>
          </div>

          <BaseButton
            size="sm"
            variant="ghost"
            :disabled="saving"
            @click="duplicateDocument"
          >
            <template #icon>
              <IconCopy />
            </template>{{ t('overlays.documents.duplicate') }}
          </BaseButton>

          <BaseButton
            size="sm"
            variant="ghost"
            class="[color:var(--color-danger-hover)]"
            :disabled="saving"
            @click="requestDelete"
          >
            <template #icon>
              <IconTrash />
            </template>{{ t('overlays.documents.delete') }}
          </BaseButton>
        </div>
      </template>
    </EditorWorkspace>

    <BaseConfirmDialog
      v-model:open="confirmOpen"
      :title="pendingAction?.type === 'delete' ? t('overlays.documents.delete') : t('overlays.editor.discardTitle')"
      :message="pendingAction?.type === 'delete' ? t('overlays.documents.deleteMessage', { name: pendingDeleteName }) : t('overlays.editor.discardMessage', { name: draft?.title ?? '' })"
      :confirm-label="pendingAction?.type === 'delete' ? t('overlays.documents.delete') : t('overlays.editor.discardConfirm')"
      :danger="pendingAction?.type === 'delete'"
      @confirm="pendingAction?.type === 'delete' ? confirmDelete() : confirmAction()"
      @update:open="onConfirmToggle"
    />
  </div>
</template>
