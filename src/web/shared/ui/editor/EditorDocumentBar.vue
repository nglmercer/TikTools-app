<script setup lang="ts">
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import EditorHistoryControls from '@/shared/ui/editor/EditorHistoryControls.vue';

withDefaults(
  defineProps<{
    dirty: boolean;
    canUndo: boolean;
    canRedo: boolean;
    dirtyLabel: string;
    undoLabel: string;
    redoLabel: string;
    discardLabel: string;
    saveLabel: string;
    disabled?: boolean;
    saveDisabled?: boolean;
  }>(),
  { disabled: false, saveDisabled: false },
);

const emit = defineEmits<{ undo: []; redo: []; discard: []; save: [] }>();
</script>

<template>
  <div class="editor-document-bar">
    <div class="editor-document-bar__document">
      <slot name="document" />
      <span
        v-if="dirty"
        class="editor-document-bar__dirty"
      >{{ dirtyLabel }}</span>
    </div>
    <div class="editor-document-bar__actions">
      <EditorHistoryControls
        :can-undo="canUndo"
        :can-redo="canRedo"
        :undo-label="undoLabel"
        :redo-label="redoLabel"
        :disabled="disabled"
        @undo="emit('undo')"
        @redo="emit('redo')"
      />
      <slot name="actions" />
      <BaseButton
        size="sm"
        :disabled="!dirty || disabled"
        @click="emit('discard')"
      >
        {{ discardLabel }}
      </BaseButton>
      <BaseButton
        size="sm"
        variant="primary"
        :disabled="!dirty || disabled || saveDisabled"
        @click="emit('save')"
      >
        {{ saveLabel }}
      </BaseButton>
    </div>
  </div>
</template>
