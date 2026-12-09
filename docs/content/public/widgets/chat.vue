<script setup lang="ts">
import { onMounted, ref } from "vue";
import { animate } from "animejs";

interface Emote {
  id: string;
  imageUrl: string;
}

const props = defineProps<{
  name: string;
  username: string;
  avatarUrl: string;
  message: string;
  emoteOnly: boolean;
  emotes: Emote[];
}>();
const card = ref<HTMLElement | null>(null);

onMounted(() => {
  if (card.value) {
    animate(card.value, {
      opacity: [0, 1],
      translateX: [-18, 0],
      duration: 420,
      ease: "outExpo",
    });
  }
});
</script>
<template>
  <div ref="card" class="mb-2 flex items-start gap-3 rounded-md bg-[#16161ddb] px-4 py-3 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-9 w-9 shrink-0 rounded-full object-cover" />
    <div v-else class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-sm font-extrabold">{{ name[0] }}</div>
    <div class="min-w-0">
      <p class="truncate text-sm font-bold">{{ name }}<span class="ml-2 text-xs font-normal text-[#ffffff80]">{{ username }}</span></p>
      <p class="text-sm text-[#ffffffd9]">{{ message }}<img v-for="emote in emotes" :key="emote.id" :src="emote.imageUrl" alt="" referrerpolicy="no-referrer" class="inline h-5 w-5 object-contain" /></p>
    </div>
  </div>
</template>
