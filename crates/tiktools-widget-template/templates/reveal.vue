<script setup lang="ts">
import { onMounted, ref } from "vue";
import { animate } from "animejs";

const props = defineProps<{ winner: string }>();
const card = ref<HTMLElement | null>(null);
const trophy = ref<HTMLElement | null>(null);

onMounted(() => {
  if (card.value) {
    animate(card.value, { scale: [0.7, 1], opacity: [0, 1], duration: 650, ease: "outElastic" });
  }
  if (trophy.value) {
    animate(trophy.value, {
      translateY: [0, -8, 0],
      duration: 1100,
      loop: true,
      ease: "inOutQuad",
    });
  }
});
</script>
<template>
  <div ref="card" class="rounded-md bg-[linear-gradient(160deg,#2b2413,#12121a)] px-8 py-6 text-center text-white shadow-lg">
    <span ref="trophy" class="mb-2 inline-block text-[#fbbf24]">
      <svg viewBox="0 0 24 24" width="34" height="34" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9H4.5a2.5 2.5 0 0 1 0-5H6"/><path d="M18 9h1.5a2.5 2.5 0 0 0 0-5H18"/><path d="M4 22h16"/><path d="M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22"/><path d="M14 14.66V17c0 .55-.47.98-.97 1.21C16.15 18.75 17 20.24 17 22"/><path d="M18 2H6v7a6 6 0 0 0 12 0V2Z"/></svg>
    </span>
    <p class="text-xs font-bold tracking-widest text-[#fbbf24] uppercase">Winner</p>
    <p class="mt-2 text-3xl font-extrabold">{{ winner }}</p>
  </div>
</template>
