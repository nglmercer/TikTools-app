<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { animate } from "animejs";

interface LikeRow {
  rank: number;
  name: string;
  username: string;
  avatarUrl: string;
  count: number;
  score: number;
}

const props = defineProps<{ rows: LikeRow[]; degraded: boolean }>();
const listEl = ref<HTMLElement | null>(null);

function countUp(): void {
  if (!listEl.value) return;
  const spans = listEl.value.querySelectorAll(".likes-count");
  spans.forEach((span: Element, i: number) => {
    const row = props.rows[i];
    if (!row) return;
    const proxy = { v: 0 };
    animate(proxy, {
      v: row.count,
      duration: 700,
      delay: i * 90,
      ease: "outExpo",
      onUpdate: () => {
        span.textContent = "x" + Math.round(proxy.v);
      },
    });
  });
}

onMounted(countUp);
watch(() => props.rows, countUp, { deep: true });
</script>
<template>
  <section class="animate-fade-in-up rounded-md bg-[linear-gradient(160deg,#221826,#12121a)] px-5 py-4 text-white shadow-lg">
    <div class="mb-3 flex items-center gap-2">
      <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" class="text-[#fb7185]"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>
      <h2 class="text-lg font-extrabold text-[#fb7185]">Top likes</h2>
    </div>
    <ol ref="listEl" class="grid gap-2">
      <li v-for="row in rows" :key="row.rank" class="animate-fade-in flex items-center gap-3 rounded-md bg-[#ffffff08] px-2 py-1" :style="'animation-delay:' + row.rank * 90 + 'ms'">
        <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-extrabold" :class="row.rank === 1 ? 'bg-[#ffd700] text-[#101018]' : row.rank === 2 ? 'bg-[#c7ccd6] text-[#101018]' : row.rank === 3 ? 'bg-[#e09a63] text-[#101018]' : 'bg-[#2a2a3a] text-white'">{{ row.rank }}</span>
        <img v-if="row.avatarUrl" :src="row.avatarUrl" alt="" referrerpolicy="no-referrer" class="h-8 w-8 shrink-0 rounded-full object-cover" />
        <span v-else class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#2a2a3d] text-xs font-extrabold">{{ row.name[0] }}</span>
        <span class="min-w-0 flex-1 truncate font-bold">{{ row.name }}</span>
        <span class="likes-count font-extrabold text-[#fb7185]">x{{ row.count }}</span>
      </li>
    </ol>
    <p v-if="degraded" class="mt-2 text-xs text-[#fbbf24]">Ranking incomplete</p>
  </section>
</template>
