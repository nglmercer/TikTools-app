<script setup lang="ts">
import { onMounted, ref } from "vue";
import { animate } from "animejs";

const props = defineProps<{ name: string; username: string; avatarUrl: string }>();
const plane = ref<HTMLElement | null>(null);

onMounted(() => {
  if (plane.value) {
    animate(plane.value, {
      translateX: [0, 16],
      translateY: [0, -12],
      rotate: [0, -14],
      duration: 850,
      ease: "outExpo",
    });
  }
});
</script>
<template>
  <div class="animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#22d3ee] bg-[linear-gradient(135deg,#1f1f30,#12121a)] px-5 py-4 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-14 w-14 shrink-0 rounded-full object-cover" />
    <div v-else class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#22d3ee] text-xl font-extrabold text-[#101018]">{{ name[0] }}</div>
    <div class="min-w-0">
      <p class="truncate text-xl font-extrabold">{{ name }}</p>
      <p class="text-sm text-[#22d3ee]">shared the LIVE!</p>
    </div>
    <span ref="plane" class="ml-auto inline-block shrink-0 text-[#22d3ee]">
      <svg viewBox="0 0 24 24" width="30" height="30" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m22 2-7 20-4-9-9-4Z"/><path d="M22 2 11 13"/></svg>
    </span>
  </div>
</template>
