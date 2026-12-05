<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { isEphemeralEvent, visibleEphemeralEvents } from '@/entities/live-event/lib/event-ephemeral.ts';
import { useFeedMotion } from '@/entities/live-event/lib/feed-motion.ts';
import { cleanHandle, eventText } from '@/entities/live-event/lib/event-text.ts';
import { eventTypeIcon } from '@/entities/live-event/lib/event-type-icon.ts';
import EventCard from '@/entities/live-event/ui/EventCard.vue';
import type { ViewerIdentity } from '@/entities/viewer/lib/viewer-profile.ts';
import type { DisplayEvent } from '@/types.ts';

const props = withDefaults(defineProps<{
  events: readonly DisplayEvent[];
  selectedEventId: number | null;
  images?: boolean;
}>(), { images: true });
const emit = defineEmits<{
  select: [event: DisplayEvent];
  'open-viewer': [viewer: ViewerIdentity];
}>();

const { t } = useI18n();
const { row: rowMotion, gift: giftMotion } = useFeedMotion(() => props.events);
const now = ref(Date.now());
let timer: ReturnType<typeof setInterval> | null = null;

onMounted(() => { timer = setInterval(() => { now.value = Date.now(); }, 1000); });
onBeforeUnmount(() => { if (timer !== null) clearInterval(timer); });

// One pass per feed update partitions permanent cards from reactions. The
// one-second expiry timer then rescans only the small reaction partition,
// rather than the whole retained buffer.
const partitioned = computed(() => {
  const permanent: DisplayEvent[] = [];
  const ephemeral: DisplayEvent[] = [];
  for (const event of props.events) {
    if (isEphemeralEvent(event)) ephemeral.push(event);
    else permanent.push(event);
  }
  return { permanent, ephemeral };
});
/** Chat, gifts, follows and shares stay on the wall; reactions fade out. */
const important = computed(() => partitioned.value.permanent);
// Keep only the newest like/join so the reaction strip stays a single compact line.
const reactions = computed(() => visibleEphemeralEvents(partitioned.value.ephemeral, now.value, 1));

function reactionText(event: DisplayEvent): string {
  const value = eventText(event, (key, params) => String(t(key, params ?? {})));
  return value.length > 48 ? `${value.slice(0, 47)}…` : value;
}
</script>

<template>
  <div class="live-stage">
    <div
      class="live-stage__cards"
      role="list"
    >
      <EventCard
        v-for="event in important"
        :key="event.id"
        :event="event"
        :images="images"
        :selected="event.id === selectedEventId"
        :motion="event.kind === 'gift' ? giftMotion : rowMotion"
        @select="emit('select', $event)"
        @open-viewer="emit('open-viewer', $event)"
      />
      <p
        v-if="!important.length"
        class="live-stage__hint"
      >
        {{ t('feed.stage.reactionsOnly') }}
      </p>
    </div>
    <!-- Reactions append at the end, one per line: new events never push the
         permanent chat cards around. -->
    <TransitionGroup
      v-if="reactions.length"
      name="reaction"
      tag="div"
      class="live-stage__reactions"
      role="status"
      :aria-label="t('feed.stage.reactions')"
    >
      <span
        v-for="reaction in reactions"
        :key="reaction.id"
        class="live-stage__reaction"
        :class="`live-stage__reaction--${reaction.kind}`"
        :data-event-id="reaction.id"
      >
        <component
          :is="eventTypeIcon(reaction)"
          :size="12"
        />
        <strong>{{ cleanHandle(reaction.author) }}</strong>
        <span>{{ reactionText(reaction) }}</span>
      </span>
    </TransitionGroup>
  </div>
</template>
