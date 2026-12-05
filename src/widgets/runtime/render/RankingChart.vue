<script setup lang="ts">
/**
 * Closed ranking visualization renderer — rows, bar, pie, donut and poll
 * modes over a validated host snapshot. Migrated verbatim from the legacy
 * ranking widget; rendering logic is intentionally identical.
 */
import { computed } from 'vue';
import type { RankingSnapshot } from '../../shared/ranking-controller.ts';

const props = withDefaults(defineProps<{
  snapshot: RankingSnapshot | null;
  visualization: 'ranking' | 'bar' | 'pie' | 'donut' | 'poll';
  title?: string;
  showLabels?: boolean;
  showPercentages?: boolean;
  showLegend?: boolean;
}>(), { title: 'Ranking', showLabels: true, showPercentages: false, showLegend: true });

// The first slice follows the editor accent; the rest keep a readable palette.
const colors = ['var(--widget-accent, #fb7185)', '#38bdf8', '#a78bfa', '#fbbf24', '#34d399', '#f472b6', '#a3e635', '#fb923c'];

// A custom title wins; the default adapts to the poll visualization.
const title = computed(() => props.title === 'Ranking' && props.visualization === 'poll' ? 'Poll' : props.title);
const visibleEntries = computed(() => props.snapshot?.entries.slice(0, 100) ?? []);
const displayedTotal = computed(() => visibleEntries.value.reduce((sum, entry) => sum + entry.score, 0));
const total = computed(() => props.snapshot?.totalScore ?? 0);
const remainder = computed(() => Math.max(0, total.value - displayedTotal.value));
const isChart = computed(() => props.visualization === 'pie' || props.visualization === 'donut');
const percentage = (score: number) => total.value ? `${(score / total.value * 100).toFixed(1)}%` : '0.0%';
const gradient = computed(() => {
  if (!total.value || !props.snapshot) return '#374151';
  let at = 0;
  const segments = visibleEntries.value.map((entry, index) => {
    const start = at;
    at += entry.score / total.value * 100;
    return `${colors[index % colors.length]} ${start}% ${at}%`;
  });
  if (remainder.value) segments.push(`#71717a ${at}% 100%`);
  return `conic-gradient(${segments.join(', ')})`;
});
const maximum = computed(() => visibleEntries.value.reduce((max, entry) => Math.max(max, entry.score), 1));
</script>

<template>
  <section class="ranking-card" aria-label="Ranking" role="status">
    <header><strong v-if="title">{{ title }}</strong><span v-if="snapshot?.paused">Paused</span><span v-if="snapshot?.integrityStatus === 'degraded'">Incomplete</span></header>
    <p v-if="!snapshot" class="empty">Waiting for ranking…</p>
    <p v-else-if="!snapshot.entries.length" class="empty">No contributions yet</p>
    <template v-else>
      <div v-if="isChart" class="chart" :class="{ donut: visualization === 'donut' }" :style="{ background: gradient }" aria-hidden="true"><span v-if="visualization === 'donut'">{{ total.toLocaleString() }}</span></div>
      <TransitionGroup v-if="!isChart || showLegend" name="ranking" tag="ol" class="rows">
        <li v-for="(entry, index) in visibleEntries" :key="entry.key">
          <span class="rank" :style="{ color: colors[index % colors.length] }">{{ entry.rank }}</span>
          <img v-if="entry.avatarUrl || entry.iconUrl" class="avatar" :src="entry.avatarUrl || entry.iconUrl" alt="" referrerpolicy="no-referrer">
          <span v-if="showLabels" class="name">{{ entry.label }}</span><span v-else class="name"></span>
          <span class="score">{{ entry.score.toLocaleString() }}</span><span v-if="showPercentages || visualization === 'poll'" class="percentage">{{ percentage(entry.score) }}</span>
          <span v-if="visualization === 'bar' || visualization === 'poll'" class="bar" :class="{ 'poll-bar': visualization === 'poll' }" :style="{ width: `${visualization === 'poll' ? (total ? entry.score / total * 100 : 0) : entry.score / maximum * 100}%`, background: colors[index % colors.length] }"></span>
        </li>
        <li v-if="isChart && remainder > 0" class="other"><span class="rank">●</span><span class="name">Other</span><span class="score">{{ remainder.toLocaleString() }}</span><span v-if="showPercentages" class="percentage">{{ percentage(remainder) }}</span></li>
      </TransitionGroup>
    </template>
  </section>
</template>
