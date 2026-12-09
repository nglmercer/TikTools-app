<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { animate } from "animejs";

interface RankingRow {
  rank: number;
  label: string;
  score: number;
  percent: string;
  avatarUrl: string;
  iconUrl: string;
}

const props = defineProps<{ rows: RankingRow[]; total: number; paused: boolean }>();
const listEl = ref<HTMLElement | null>(null);

function growBars(): void {
  if (!listEl.value) return;
  listEl.value.querySelectorAll(".ranking-bar").forEach((bar: Element, i: number) => {
    animate(bar, {
      scaleX: [0, 1],
      duration: 750,
      delay: i * 90,
      ease: "outExpo",
    });
  });
}

onMounted(growBars);
watch(() => props.rows, growBars, { deep: true });
</script>
<template>
  <section class="animate-fade-in-up rounded-md bg-[linear-gradient(160deg,#1b1b2c,#12121a)] px-5 py-4 text-white shadow-lg">
    <div class="mb-3 flex items-center gap-2">
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-[#fb7185]"><path d="M6 9H4.5a2.5 2.5 0 0 1 0-5H6"/><path d="M18 9h1.5a2.5 2.5 0 0 0 0-5H18"/><path d="M4 22h16"/><path d="M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22"/><path d="M14 14.66V17c0 .55-.47.98-.97 1.21C16.15 18.75 17 20.24 17 22"/><path d="M18 2H6v7a6 6 0 0 0 12 0V2Z"/></svg>
      <h2 class="text-lg font-extrabold text-[#fb7185]">Ranking</h2>
      <span v-if="paused" class="ml-auto rounded-full bg-[#fbbf2433] px-2 py-0 text-xs font-bold text-[#fbbf24]">Paused</span>
    </div>
    <ol ref="listEl" class="grid gap-2">
      <li v-for="row in rows" :key="row.rank" class="animate-fade-in relative flex items-center gap-3 overflow-hidden rounded-md bg-[#ffffff08] px-2 py-2" :style="'animation-delay:' + row.rank * 90 + 'ms'">
        <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-extrabold" :class="row.rank === 1 ? 'bg-[#ffd700] text-[#101018]' : row.rank === 2 ? 'bg-[#c7ccd6] text-[#101018]' : row.rank === 3 ? 'bg-[#e09a63] text-[#101018]' : 'bg-[#2a2a3a] text-white'">{{ row.rank }}</span>
        <img v-if="row.avatarUrl" :src="row.avatarUrl" alt="" referrerpolicy="no-referrer" class="h-8 w-8 shrink-0 rounded-full object-cover" />
        <span v-else class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-xs font-extrabold">{{ row.label[0] }}</span>
        <span class="min-w-0 flex-1 truncate font-bold">{{ row.label }}</span>
        <span class="text-xs text-[#ffffff80]">{{ row.percent }}</span>
        <span class="font-extrabold">{{ row.score }}</span>
        <span class="ranking-bar absolute bottom-0 left-0 h-0.5 origin-left bg-[#fb7185]" :style="'width:' + row.percent" />
      </li>
    </ol>
  </section>
</template>
