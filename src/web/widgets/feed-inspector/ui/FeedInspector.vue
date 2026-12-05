<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { eventText, formatEventTime } from '@/entities/live-event/lib/event-text.ts';
import EventDetails from '@/entities/live-event/ui/EventDetails.vue';
import type { ViewerIdentity } from '@/entities/viewer/lib/viewer-profile.ts';
import TopViewersList from '@/entities/viewer/ui/TopViewersList.vue';
import { rankingLeaders } from '@/entities/viewer/lib/top-viewers.ts';
import type { RankingSnapshot } from '../../../../widgets/shared/ranking-controller.ts';
import TopLikesList from '@/entities/viewer/ui/TopLikesList.vue';
import ViewerProfile from '@/entities/viewer/ui/ViewerProfile.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import { onSwipe } from '@/shared/lib/touch-gestures.ts';
import BaseSegmented from '@/shared/ui/segmented/BaseSegmented.vue';
import BaseTabs from '@/shared/ui/tabs/BaseTabs.vue';
import type { DisplayEvent, LikeLeaderPayload, TopViewerPayload, UserCardUser, ViewerRecord } from '@/types.ts';
import type { InspectorTab } from '../model/inspector-tab.ts';

const props = withDefaults(
  defineProps<{
    event: DisplayEvent | null;
    viewer: UserCardUser | null;
    messages: readonly DisplayEvent[];
    topViewers: readonly TopViewerPayload[];
    likeLeaders: readonly LikeLeaderPayload[];
    leaderboard: readonly ViewerRecord[];
    topRanking?: RankingSnapshot | null;
    likesRanking?: RankingSnapshot | null;
    images?: boolean;
  }>(),
  { images: true, topRanking: null, likesRanking: null },
);

const tab = defineModel<InspectorTab>('tab', { required: true });

const emit = defineEmits<{
  close: [];
  'open-viewer': [viewer: ViewerIdentity];
  'select-event': [event: DisplayEvent];
}>();

const { t, locale } = useI18n();
const viewerMode = ref<'top' | 'likes'>('top');
const viewerModes = computed(() => [
  { value: 'top' as const, label: t('feed.viewers.filterTop') },
  { value: 'likes' as const, label: t('feed.viewers.filterLikes') },
]);

// The host likes ranking is authoritative once provisioned for this room;
// the legacy core projection only covers hosts without the ranking engine.
const likes = computed(() => (props.likesRanking ? rankingLeaders(props.likesRanking) : props.likeLeaders));

// Phones show the inspector as a bottom sheet: swiping its header down
// dismisses it. Bound to the header so scrolling the list never closes it.
const panel = ref<{ $el: HTMLElement } | null>(null);
let disposeSwipe: (() => void) | null = null;
onMounted(() => {
  const header = panel.value?.$el.querySelector('.base-panel__header');
  if (!header) return;
  disposeSwipe = onSwipe(header, {
    threshold: 40,
    enabled: () => typeof window.matchMedia === 'function' && window.matchMedia('(width < 700px)').matches,
    onSwipe: (direction) => { if (direction === 'down') emit('close'); },
  });
});
onBeforeUnmount(() => disposeSwipe?.());

const tabs = computed(() => [
  { value: 'viewers' as const, label: t('feed.inspector.viewers'), guide: 'feed-inspector-tab-viewers' },
  { value: 'event' as const, label: t('feed.inspector.details'), disabled: !props.event, guide: 'feed-inspector-tab-event' },
  { value: 'user' as const, label: t('feed.inspector.profile'), disabled: !props.viewer, guide: 'feed-inspector-tab-user' },
]);
</script>

<template>
  <BasePanel
    ref="panel"
    class="feed-inspector"
    data-guide="feed-inspector"
    :title="t('feed.inspector.title')"
    flush
  >
    <template #actions>
      <BaseIconButton
        :label="t('feed.inspector.hide')"
        size="sm"
        @click="emit('close')"
      >
        <IconClose />
      </BaseIconButton>
    </template>
    <BaseTabs
      v-model="tab"
      class="feed-inspector__tabs"
      :tabs="tabs"
    >
      <template #default="{ value }">
        <div class="feed-inspector__body">
          <template v-if="value === 'viewers'">
            <div class="feed-inspector__viewer-bar" data-guide="feed-inspector-viewers">
              <BaseSegmented
                v-model="viewerMode"
                class="feed-inspector__viewer-filter"
                :options="viewerModes"
              />
            </div>
            <TopLikesList
              v-if="viewerMode === 'likes'"
              :leaders="likes"
              :images="images"
              @select="emit('open-viewer', $event)"
            />
            <TopViewersList
              v-else
              :top-viewers="topViewers"
              :leaderboard="leaderboard"
              :ranking="topRanking"
              :images="images"
              @select="emit('open-viewer', $event)"
            />
          </template>
          <template v-else-if="value === 'event'">
            <EventDetails
              v-if="event"
              data-guide="feed-inspector-details"
              :event="event"
              :images="images"
              @open-viewer="emit('open-viewer', $event)"
            />
            <p
              v-else
              class="feed-inspector__empty"
            >
              {{ t('feed.inspector.emptyEvent') }}
            </p>
          </template>
          <template v-else>
            <ViewerProfile
              v-if="viewer"
              data-guide="feed-inspector-profile"
              :viewer="viewer"
              :images="images"
            >
              <section class="feed-inspector__messages">
                <h3 class="feed-inspector__heading">
                  {{ t('feed.profile.recentMessages') }}
                  <span class="feed-inspector__count">{{ messages.length }}</span>
                </h3>
                <ol
                  v-if="messages.length"
                  class="feed-inspector__list"
                >
                  <li
                    v-for="message in messages"
                    :key="message.id"
                  >
                    <button
                      class="feed-inspector__message"
                      type="button"
                      @click="emit('select-event', message)"
                    >
                      <span class="feed-inspector__message-text">{{ eventText(message, t) }}</span>
                      <time class="feed-inspector__message-time">{{ formatEventTime(message.receivedAt, locale) }}</time>
                    </button>
                  </li>
                </ol>
                <p
                  v-else
                  class="feed-inspector__empty"
                >
                  {{ t('feed.profile.noMessages') }}
                </p>
              </section>
            </ViewerProfile>
            <p
              v-else
              class="feed-inspector__empty"
            >
              {{ t('feed.inspector.emptyUser') }}
            </p>
          </template>
        </div>
      </template>
    </BaseTabs>
  </BasePanel>
</template>
