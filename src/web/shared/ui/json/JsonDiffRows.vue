<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import IconExpandAll from '@/shared/ui/icon/icons/IconExpandAll.vue';
import { segmentLine } from './json-diff.ts';
import { sideOld, sideNew, unifiedDiffRows, type DiffViewItem, type DiffViewLine } from './json-diff-view.ts';

const props = defineProps<{ items: readonly DiffViewItem[]; layout: 'unified' | 'side-by-side' }>();
const emit = defineEmits<{ unfold: [start: number] }>();
const { t } = useI18n();
const unified = computed(() => unifiedDiffRows(props.items));
const markerLabel = (kind: DiffViewLine['kind']): string => (kind === 'added' ? t('jsonView.lineAdded') : kind === 'removed' ? t('jsonView.lineRemoved') : '');
</script>

<template>
  <template v-if="layout === 'unified'">
    <template
      v-for="item in unified"
      :key="item.key"
    >
      <button
        v-if="item.type === 'fold'"
        class="base-json-diff__fold"
        type="button"
        @click="emit('unfold', item.key)"
      >
        <IconExpandAll />
        <span>{{ t('jsonView.unchanged', { count: item.count }) }}</span>
      </button>
      <div
        v-else
        class="base-json-diff__line base-json-diff__unified"
        :class="`base-json-diff__line--${item.line.kind}`"
      >
        <span
          class="base-json-diff__number"
          aria-hidden="true"
        >{{ item.oldNumber }}</span>
        <span
          class="base-json-diff__number"
          aria-hidden="true"
        >{{ item.newNumber }}</span>
        <span class="base-json-diff__marker"><span aria-hidden="true">{{ item.line.marker }}</span><span
          v-if="item.line.kind !== 'unchanged'"
          class="base-json-diff__sr"
        >{{ markerLabel(item.line.kind) }}</span></span>
        <span class="base-json-diff__text"><span
          v-for="(segment, at) in segmentLine(item.line.tokens, item.line.ranges)"
          :key="at"
          :class="[`json-token--${segment.kind}`, segment.changed && `base-json-diff__word base-json-diff__word--${item.line.kind}`]"
        >{{ segment.text }}</span>{{ '\n' }}</span>
      </div>
    </template>
  </template>
  <template v-else>
    <template
      v-for="item in items"
      :key="item.key"
    >
      <button
        v-if="item.type === 'fold'"
        class="base-json-diff__fold"
        type="button"
        @click="emit('unfold', item.key)"
      >
        <IconExpandAll />
        <span>{{ t('jsonView.unchanged', { count: item.count }) }}</span>
      </button>
      <div
        v-else
        class="base-json-diff__split"
      >
        <template
          v-for="(line, side) in [sideOld(item.row), sideNew(item.row)]"
          :key="side"
        >
          <div
            class="base-json-diff__line base-json-diff__half"
            :class="line ? `base-json-diff__line--${line.kind}` : 'base-json-diff__line--empty'"
          >
            <span
              class="base-json-diff__number"
              aria-hidden="true"
            >{{ line?.number }}</span>
            <span class="base-json-diff__marker"><span aria-hidden="true">{{ line?.marker }}</span><span
              v-if="line && line.kind !== 'unchanged'"
              class="base-json-diff__sr"
            >{{ markerLabel(line.kind) }}</span></span>
            <span class="base-json-diff__text"><template v-if="line"><span
              v-for="(segment, at) in segmentLine(line.tokens, line.ranges)"
              :key="at"
              :class="[`json-token--${segment.kind}`, segment.changed && `base-json-diff__word base-json-diff__word--${line.kind}`]"
            >{{ segment.text }}</span>{{ '\n' }}</template></span>
          </div>
        </template>
      </div>
    </template>
  </template>
</template>
