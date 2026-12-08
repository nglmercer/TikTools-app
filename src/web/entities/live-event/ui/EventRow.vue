<script setup lang="ts">
import type { ViewerIdentity } from '@/entities/viewer/lib/viewer-profile.ts';
import type { DisplayEvent } from '@/types.ts';
import { eventViewDefaults, useEventDisplay, type EventViewProps } from '../model/use-event-display.ts';
import ViewerAvatar from '@/entities/viewer/ui/ViewerAvatar.vue';
import ChatRichText from './ChatRichText.vue';

const props = withDefaults(defineProps<EventViewProps>(), eventViewDefaults);
const emit = defineEmits<{
  select: [event: DisplayEvent];
  'open-viewer': [viewer: ViewerIdentity];
}>();

const { t, handle, name, text, rich, time, giftImage, markGiftImageFailed, openViewer } = useEventDisplay(
  props,
  (viewer) => emit('open-viewer', viewer),
);
</script>

<template>
  <div
    v-motion="motion"
    class="event-row"
    :class="[`event-row--${event.kind}`, { 'event-row--selected': selected }]"
    :data-event-id="event.id"
    role="listitem"
    :aria-current="selected || undefined"
  >
    <button
      class="event-row__author"
      type="button"
      :title="`@${handle}`"
      :aria-label="t('feed.openProfile', { viewer: `@${handle}` })"
      @click="openViewer"
    >
      <ViewerAvatar
        :handle="handle"
        :src="images ? event.avatarUrl : undefined"
        :size="20"
      />
      <span class="event-row__name">{{ name }}</span>
      <span
        v-if="event.isModerator"
        class="event-role-badge event-role-badge--moderator"
        :title="t('feed.roles.moderator')"
        :aria-label="t('feed.roles.moderator')"
      >{{ t('feed.roles.moderatorShort') }}</span>
      <span
        v-if="event.isSubscriber"
        class="event-role-badge event-role-badge--subscriber"
        :title="t('feed.roles.subscriber')"
        :aria-label="t('feed.roles.subscriber')"
      >{{ t('feed.roles.subscriberShort') }}</span>
    </button>
    <button
      class="event-row__content"
      type="button"
      :title="text"
      :aria-label="t('feed.openDetails', { viewer: name })"
      @click="emit('select', event)"
    >
      <img
        v-if="giftImage"
        class="event-row__gift"
        :src="giftImage"
        :alt="event.giftDetails?.name"
        decoding="async"
        referrerpolicy="no-referrer"
        @error="markGiftImageFailed"
      >
      <span
        v-else-if="event.kind === 'gift'"
        class="event-row__gift"
        role="img"
        :aria-label="event.giftDetails?.name || 'Gift'"
      >🎁</span>
      <span class="event-row__text">
        <ChatRichText
          v-if="rich"
          :text="text"
          :emotes="event.emotes"
          :images="images"
        />
        <template v-else>{{ text }}</template>
      </span>
    </button>
    <time
      class="event-row__time"
      :datetime="new Date(event.receivedAt).toISOString()"
    >{{ time }}</time>
  </div>
</template>
