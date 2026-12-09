<script setup lang="ts">
/**
 * Template code editor: a transparent textarea over a highlighted `<pre>`.
 * The highlight underlay must share metrics exactly (font, padding, line
 * height, wrapping) — both layers carry the same recipe classes below.
 * Hand-made highlighting (`highlight-template.ts`) instead of a library:
 * the grammar is a restricted Vue subset, so a scanner is exact and free.
 */
import { computed, ref, watch } from 'vue';
import { tokenizeTemplate } from './highlight-template.ts';

const props = withDefaults(defineProps<{
  rows?: number;
  ariaLabel?: string;
  disabled?: boolean;
}>(), { rows: 16, ariaLabel: undefined, disabled: false });

const model = defineModel<string>({ default: '' });
const input = ref<HTMLTextAreaElement | null>(null);
const highlight = ref<HTMLElement | null>(null);

const tokens = computed(() => {
  const list = tokenizeTemplate(model.value);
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

watch(model, () => {
  syncScroll();
});

defineExpose({
  focus: () => input.value?.focus(),
  selection: () => (input.value ? { start: input.value.selectionStart ?? 0, end: input.value.selectionEnd ?? 0 } : null),
  setSelection: (start: number, end: number = start) => input.value?.setSelectionRange(start, end),
});
</script>

<template>
  <div class="code-editor">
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
      @scroll="syncScroll"
    ></textarea>
  </div>
</template>
