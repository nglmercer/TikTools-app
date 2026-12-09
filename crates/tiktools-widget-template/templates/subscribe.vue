<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { animate } from "animejs";

const props = defineProps<{ name: string; username: string; avatarUrl: string }>();
const letters = computed(() => props.name.split(""));
const card = ref<HTMLElement | null>(null);

onMounted(() => {
  if (!card.value) return;
  animate(card.value, { scale: [0.82, 1], duration: 700, ease: "outElastic" });
  animate(card.value.querySelectorAll(".subscribe-letter"), {
    opacity: [0, 1],
    translateY: [10, 0],
    duration: 400,
    delay: (_el: unknown, i: number) => 120 + i * 30,
    ease: "outExpo",
  });
});
</script>
<template>
  <div ref="card" class="animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#fb7185] bg-[linear-gradient(135deg,#2b1d2b,#12121a)] px-5 py-4 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-14 w-14 shrink-0 rounded-full object-cover" />
    <div v-else class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#fb7185] text-xl font-extrabold text-[#101018]">{{ name[0] }}</div>
    <div class="min-w-0">
      <p class="text-xs font-bold tracking-widest text-[#fb7185] uppercase">New subscriber</p>
      <p class="truncate text-xl font-extrabold"><span v-for="(ch, i) in letters" :key="i" class="subscribe-letter inline-block">{{ ch }}</span></p>
      <p class="text-sm text-[#ffffffb3]">just subscribed!</p>
    </div>
  </div>
</template>
