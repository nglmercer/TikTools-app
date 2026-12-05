<script setup lang="ts">
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';

export interface EntityItem { id: string; title: string; subtitle: string }

defineProps<{ title: string; createLabel: string; emptyLabel: string; items: EntityItem[]; selected: string | null }>();
const emit = defineEmits<{ select: [id: string]; create: [] }>();
</script>

<template>
  <BasePanel
    :title="title"
    flush
  >
    <template #actions>
      <BaseButton
        size="sm"
        variant="primary"
        @click="emit('create')"
      >
        {{ createLabel }}
      </BaseButton>
    </template>
    <ul
      v-if="items.length"
      class="entity-list"
    >
      <li
        v-for="item in items"
        :key="item.id"
      >
        <button
          type="button"
          class="entity-list__item"
          :class="{ 'entity-list__item--active': item.id === selected }"
          :data-item="item.id"
          @click="emit('select', item.id)"
        >
          <strong>{{ item.title }}</strong>
          <span>{{ item.subtitle }}</span>
        </button>
      </li>
    </ul>
    <p
      v-else
      class="entity-list__empty"
    >
      {{ emptyLabel }}
    </p>
  </BasePanel>
</template>
