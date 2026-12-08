<script setup lang="ts">
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import EditorHistoryControls from '@/shared/ui/editor/EditorHistoryControls.vue';
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';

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
    /** Pages that render discard/save in a footer instead of the header pass false. */
    showDiscard?: boolean;
    showSave?: boolean;
  }>(),
  { disabled: false, saveDisabled: false, showDiscard: true, showSave: true },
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
        v-if="showDiscard"
        size="sm"
        :aria-label="discardLabel"
        :disabled="!dirty || disabled"
        @click="emit('discard')"
      >
        <template #icon>
          <IconClose />
        </template>{{ discardLabel }}
      </BaseButton>
      <BaseButton
        v-if="showSave"
        size="sm"
        variant="primary"
        :aria-label="saveLabel"
        :disabled="!dirty || disabled || saveDisabled"
        @click="emit('save')"
      >
        <template #icon>
          <IconCheck />
        </template>{{ saveLabel }}
      </BaseButton>
    </div>
  </div>
</template>
