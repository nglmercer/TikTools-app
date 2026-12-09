import type { Component } from 'vue';
import IconChart from '@/shared/ui/icon/icons/IconChart.vue';
import IconChat from '@/shared/ui/icon/icons/IconChat.vue';
import IconCoins from '@/shared/ui/icon/icons/IconCoins.vue';
import IconGift from '@/shared/ui/icon/icons/IconGift.vue';
import IconHeart from '@/shared/ui/icon/icons/IconHeart.vue';
import IconImage from '@/shared/ui/icon/icons/IconImage.vue';
import IconInfo from '@/shared/ui/icon/icons/IconInfo.vue';
import IconLink from '@/shared/ui/icon/icons/IconLink.vue';
import IconMapPin from '@/shared/ui/icon/icons/IconMapPin.vue';
import IconRows from '@/shared/ui/icon/icons/IconRows.vue';
import IconSliders from '@/shared/ui/icon/icons/IconSliders.vue';
import IconTrophy from '@/shared/ui/icon/icons/IconTrophy.vue';
import IconUser from '@/shared/ui/icon/icons/IconUser.vue';
import IconUsers from '@/shared/ui/icon/icons/IconUsers.vue';
import type { DisplayEvent, EventFilter } from '@/types.ts';

/** One recognizable glyph per event type for the live-feed cards. */
export function eventTypeIcon(event: DisplayEvent): Component {
  if (event.kind === 'gift') return IconCoins;
  if (event.kind === 'like') return IconHeart;
  if (event.kind === 'member') return event.i18nKey === 'joinedLive' ? IconUser : IconInfo;
  if (event.kind === 'social') return event.i18nKey === 'sharedLive' || event.i18nKey === 'reposted' ? IconLink : IconHeart;
  if (event.kind === 'subscribe') return IconTrophy;
  if (event.kind === 'envelope') return IconGift;
  if (event.kind === 'control') return IconSliders;
  if (event.kind === 'question') return IconInfo;
  if (event.kind === 'room_pin') return IconMapPin;
  if (event.kind === 'room_notice') return IconChat;
  if (event.kind === 'banner') return IconImage;
  if (event.kind === 'goal_update') return IconChart;
  if (event.kind === 'link_mic') return IconUsers;
  return IconChat;
}

/** Icon for each filter option of the live feed select. */
export function filterIcon(filter: EventFilter): Component {
  switch (filter) {
    case 'all': return IconRows;
    case 'gift': return IconCoins;
    case 'like': return IconHeart;
    case 'follow':
    case 'join': return IconUser;
    case 'social': return IconLink;
    default: return IconChat;
  }
}
