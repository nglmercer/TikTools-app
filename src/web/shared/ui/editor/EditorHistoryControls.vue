<script setup lang="ts">
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconRedo from '@/shared/ui/icon/icons/IconRedo.vue';
import IconUndo from '@/shared/ui/icon/icons/IconUndo.vue';

withDefaults(
  defineProps<{
    canUndo: boolean;
    canRedo: boolean;
    undoLabel: string;
    redoLabel: string;
    disabled?: boolean;
  }>(),
  { disabled: false },
);

const emit = defineEmits<{ undo: []; redo: [] }>();
</script>

<template>
  <BaseIconButton
    :label="undoLabel"
    size="sm"
    :disabled="!canUndo || disabled"
    @click="emit('undo')"
  >
    <IconUndo />
  </BaseIconButton>
  <BaseIconButton
    :label="redoLabel"
    size="sm"
    :disabled="!canRedo || disabled"
    @click="emit('redo')"
  >
    <IconRedo />
  </BaseIconButton>
</template>
