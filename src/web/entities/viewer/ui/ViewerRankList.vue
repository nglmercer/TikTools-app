<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { formatCount } from '@/shared/lib/intl.ts';
import type { ViewerIdentity } from '../lib/viewer-profile.ts';
import ViewerAvatar from './ViewerAvatar.vue';

export interface ViewerRankEntry {
  key: string;
  rank: number;
  uniqueId: string;
  nickname?: string;
  avatarUrl?: string;
  score: number;
}

withDefaults(
  defineProps<{
    entries: readonly ViewerRankEntry[];
    caption?: string;
    empty: string;
    /** Extra class prefix kept for callers and tests (`<prefix>__row`). */
    prefix?: string;
    images?: boolean;
  }>(),
  { caption: '', prefix: '', images: true },
);

const emit = defineEmits<{ select: [viewer: ViewerIdentity] }>();
const { locale } = useI18n();

const displayName = (entry: ViewerRankEntry): string =>
  entry.nickname && entry.nickname !== entry.uniqueId ? entry.nickname : `@${entry.uniqueId}`;
</script>

<template>
  <div
    class="viewer-rank"
    :class="prefix"
  >
    <p
      v-if="caption && entries.length"
      class="viewer-rank__caption"
    >
      {{ caption }}
    </p>
    <ol
      v-if="entries.length"
      class="viewer-rank__list"
    >
      <li
        v-for="entry in entries"
        :key="entry.key"
      >
        <button
          class="viewer-rank__row"
          :class="prefix && `${prefix}__row`"
          type="button"
          :title="entry.nickname || entry.uniqueId"
          @click="emit('select', { uniqueId: entry.uniqueId, nickname: entry.nickname, avatarUrl: entry.avatarUrl })"
        >
          <span
            class="viewer-rank__rank"
            :class="entry.rank <= 3 && `viewer-rank__rank--${entry.rank}`"
          >{{ entry.rank }}</span>
          <ViewerAvatar
            :handle="entry.uniqueId"
            :src="images ? entry.avatarUrl : undefined"
          />
          <span class="viewer-rank__name">{{ displayName(entry) }}</span>
          <span
            v-if="entry.score > 0"
            class="viewer-rank__score"
          >{{ formatCount(entry.score, locale) }}</span>
        </button>
      </li>
    </ol>
    <p
      v-else
      class="viewer-rank__empty"
    >
      {{ empty }}
    </p>
  </div>
</template>
