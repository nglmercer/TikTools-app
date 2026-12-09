<script setup lang="ts">
/**
 * Template code editor: a transparent textarea over a highlighted `<pre>`,
 * with undo/redo (Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y), cut/copy/paste buttons
 * and an error mark for the first host diagnostic.
 *
 * Both layers share metrics (font, padding, line height, wrapping) and
 * reserve the same scrollbar gutter, so highlights cannot drift when the
 * inspector is resized. The textarea owns selection and scrolling; the
 * `<pre>` underlay mirrors its scroll position.
 */
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconRedo from '@/shared/ui/icon/icons/IconRedo.vue';
import IconUndo from '@/shared/ui/icon/icons/IconUndo.vue';
import { tokenizeTemplate, type HighlightErrorRange } from './highlight-template.ts';

const props = withDefaults(defineProps<{
  rows?: number;
  ariaLabel?: string;
  disabled?: boolean;
  /** 1-based line/column of the first host diagnostic, if any. */
  errorMark?: { line: number; column: number } | null;
}>(), { rows: 16, ariaLabel: undefined, disabled: false, errorMark: null });

const model = defineModel<string>({ default: '' });
const { t } = useI18n();
const input = ref<HTMLTextAreaElement | null>(null);
const highlight = ref<HTMLElement | null>(null);

interface HistoryEntry {
  value: string;
  caret: number;
}

const undoStack = ref<HistoryEntry[]>([]);
const redoStack = ref<HistoryEntry[]>([]);
const canUndo = computed(() => undoStack.value.length > 0);
const canRedo = computed(() => redoStack.value.length > 0);
let lastValue = model.value;
let lastPushAt = 0;
let applyingHistory = false;

const errorRange = computed<HighlightErrorRange | undefined>(() => {
  const mark = props.errorMark;
  if (!mark) return undefined;
  const lines = model.value.split('\n');
  let offset = 0;
  for (let line = 1; line < mark.line && line <= lines.length; line += 1) {
    offset += (lines[line - 1]?.length ?? 0) + 1;
  }
  const start = Math.min(offset + Math.max(0, mark.column - 1), model.value.length);
  let end = start;
  while (end < model.value.length && /\w/.test(model.value[end] ?? '')) end += 1;
  return { start, end: Math.max(end, start + 1) };
});

const tokens = computed(() => {
  const list = tokenizeTemplate(model.value, errorRange.value);
  if (model.value.endsWith('\n')) list.push({ kind: null, text: '\n' });
  return list;
});

function syncScroll(): void {
  const area = input.value;
  const pre = highlight.value;
  if (!area || !pre) return;
  pre.scrollTop = area.scrollTop;
  pre.scrollLeft = area.scrollLeft;
}

function caretOf(area: HTMLTextAreaElement | null): number {
  return area?.selectionStart ?? (model.value.length);
}

function pushHistory(previous: string, caret: number): void {
  const now = Date.now();
  const top = undoStack.value.at(-1);
  if (top && now - lastPushAt < 800) {
    top.value = previous;
    top.caret = caret;
  } else {
    undoStack.value.push({ value: previous, caret });
    if (undoStack.value.length > 200) undoStack.value.shift();
  }
  lastPushAt = now;
  redoStack.value = [];
}

function applyValue(next: string, caret: number): void {
  applyingHistory = true;
  model.value = next;
  lastValue = next;
  applyingHistory = false;
  requestAnimationFrame(() => {
    input.value?.setSelectionRange(Math.min(caret, next.length), Math.min(caret, next.length));
    input.value?.focus();
  });
}

function undo(): void {
  const entry = undoStack.value.pop();
  if (!entry) return;
  redoStack.value.push({ value: model.value, caret: caretOf(input.value) });
  applyValue(entry.value, entry.caret);
}

function redo(): void {
  const entry = redoStack.value.pop();
  if (!entry) return;
  undoStack.value.push({ value: model.value, caret: caretOf(input.value) });
  applyValue(entry.value, entry.caret);
}

function onInput(): void {
  const area = input.value;
  if (!area) return;
  pushHistory(lastValue, area.selectionStart ?? lastValue.length);
  lastValue = area.value;
  model.value = area.value;
}

function onKeydown(event: KeyboardEvent): void {
  const mod = event.ctrlKey || event.metaKey;
  if (!mod) return;
  const key = event.key.toLowerCase();
  if (key === 'z' && !event.shiftKey) {
    event.preventDefault();
    undo();
  } else if ((key === 'z' && event.shiftKey) || key === 'y') {
    event.preventDefault();
    redo();
  }
}

function selectionRange(): { start: number; end: number } {
  const area = input.value;
  return {
    start: area?.selectionStart ?? model.value.length,
    end: area?.selectionEnd ?? model.value.length,
  };
}

async function cutSelection(): Promise<void> {
  const { start, end } = selectionRange();
  if (start === end) return;
  try {
    await navigator.clipboard.writeText(model.value.slice(start, end));
  } catch {
    return;
  }
  replaceRange(start, end, '');
}

async function copySelection(): Promise<void> {
  const { start, end } = selectionRange();
  if (start === end) return;
  try {
    await navigator.clipboard.writeText(model.value.slice(start, end));
  } catch {
    // Clipboard unavailable (permissions); selection stays untouched.
  }
}

async function pasteFromClipboard(): Promise<void> {
  let text = '';
  try {
    text = await navigator.clipboard.readText();
  } catch {
    return;
  }
  if (!text) return;
  const { start, end } = selectionRange();
  replaceRange(start, end, text);
}

function replaceRange(start: number, end: number, text: string): void {
  const area = input.value;
  if (!area) return;
  pushHistory(model.value, start);
  area.setRangeText(text, start, end, 'end');
  model.value = area.value;
  lastValue = area.value;
  area.focus();
}

watch(model, (value) => {
  if (applyingHistory) return;
  if (value !== lastValue) {
    pushHistory(lastValue, value.length);
    lastValue = value;
  }
  syncScroll();
});

defineExpose({
  focus: () => input.value?.focus(),
  selection: () => (input.value ? { start: input.value.selectionStart ?? 0, end: input.value.selectionEnd ?? 0 } : null),
  setSelection: (start: number, end: number = start) => input.value?.setSelectionRange(start, end),
  undo,
  redo,
});
</script>

<template>
  <div class="code-editor">
    <div class="code-editor__toolbar">
      <BaseButton
        size="sm"
        variant="ghost"
        :disabled="!canUndo || disabled"
        :label="t('overlays.documents.undo')"
        :hint="t('overlays.documents.undo')"
        @click="undo"
      >
        <template #icon>
          <IconUndo />
        </template>
      </BaseButton>
      <BaseButton
        size="sm"
        variant="ghost"
        :disabled="!canRedo || disabled"
        :label="t('overlays.documents.redo')"
        :hint="t('overlays.documents.redo')"
        @click="redo"
      >
        <template #icon>
          <IconRedo />
        </template>
      </BaseButton>
      <span class="code-editor__toolbar-spacer" />
      <BaseButton
        size="sm"
        variant="ghost"
        :disabled="disabled"
        :label="t('overlays.documents.cut')"
        :hint="t('overlays.documents.cut')"
        @click="cutSelection"
      >
        {{ t('overlays.documents.cut') }}
      </BaseButton>
      <BaseButton
        size="sm"
        variant="ghost"
        :disabled="disabled"
        :label="t('overlays.documents.copy')"
        :hint="t('overlays.documents.copy')"
        @click="copySelection"
      >
        <template #icon>
          <IconCopy />
        </template>
      </BaseButton>
      <BaseButton
        size="sm"
        variant="ghost"
        :disabled="disabled"
        :label="t('overlays.documents.paste')"
        :hint="t('overlays.documents.paste')"
        @click="pasteFromClipboard"
      >
        {{ t('overlays.documents.paste') }}
      </BaseButton>
    </div>
    <div class="code-editor__body">
      <pre
        ref="highlight"
        class="code-editor__highlight"
        aria-hidden="true"
      ><code><template
        v-for="(token, tokenIndex) in tokens"
        :key="tokenIndex"
      ><span
        v-if="token.kind"
        :class="token.kind"
      >{{ token.text }}</span><template v-else>{{ token.text }}</template></template></code></pre>
      <textarea
        ref="input"
        v-model="model"
        class="code-editor__input"
        :rows="rows"
        :aria-label="props.ariaLabel"
        :disabled="disabled"
        spellcheck="false"
        @input="onInput"
        @keydown="onKeydown"
        @scroll="syncScroll"
      ></textarea>
    </div>
  </div>
</template>
