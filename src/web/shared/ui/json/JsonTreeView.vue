<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
import type { TreeRow } from './json-tree.ts';

defineProps<{ rows: readonly TreeRow[]; wrap: boolean }>();
const emit = defineEmits<{ toggle: [id: string] }>();
const { t } = useI18n();
</script>

<template>
  <div
    class="base-json__tree"
    :class="{ 'base-json__tree--wrap': wrap }"
  >
    <div
      v-for="row in rows"
      :key="row.id"
      class="base-json__row"
      :style="{ '--json-depth': row.depth }"
    >
      <p
        v-if="row.kind === 'more'"
        class="base-json__more"
      >
        {{ t('jsonView.moreItems', { count: row.count }) }}
      </p>
      <button
        v-else-if="row.expandable"
        class="base-json__toggle"
        type="button"
        :aria-expanded="row.open"
        @click="emit('toggle', row.id)"
      >
        <IconChevronDown
          v-if="row.open"
          class="base-json__chevron"
        />
        <IconChevronRight
          v-else
          class="base-json__chevron"
        />
        <span
          v-if="row.label !== null"
          :class="row.labelKind === 'key' ? 'json-token--key' : 'base-json__index'"
        >{{ row.label }}</span>
        <span
          v-if="row.label !== null"
          class="json-token--punct"
        >: </span>
        <span
          v-for="(token, at) in row.tokens"
          :key="at"
          :class="`json-token--${token.kind}`"
        >{{ token.text }}</span>
      </button>
      <span
        v-else
        class="base-json__leaf"
      >
        <span
          v-if="row.label !== null"
          :class="row.labelKind === 'key' ? 'json-token--key' : 'base-json__index'"
        >{{ row.label }}</span>
        <span
          v-if="row.label !== null"
          class="json-token--punct"
        >: </span>
        <span
          v-for="(token, at) in row.tokens"
          :key="at"
          :class="`json-token--${token.kind}`"
        >{{ token.text }}</span>
      </span>
    </div>
  </div>
</template>
