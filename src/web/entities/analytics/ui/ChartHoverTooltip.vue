<script setup lang="ts">
/** Floating value readout shared by the hand-rolled SVG charts: one row per
 *  visible series with its color swatch, plus an optional previous-period
 *  reference value. Positioned by the host chart through the style attr. */
defineProps<{
  title: string;
  rows: readonly { key: string; color: string; label: string; value: string; before: string | null }[];
  compareLabel?: string;
}>();
</script>

<template>
  <div
    class="chart-tooltip"
    role="presentation"
  >
    <div class="chart-tooltip__title">
      {{ title }}
    </div>
    <div
      v-for="row in rows"
      :key="row.key"
      class="chart-tooltip__row"
    >
      <span
        class="chart-tooltip__swatch"
        :style="{ background: row.color }"
      />
      <span class="chart-tooltip__label">{{ row.label }}</span>
      <span class="chart-tooltip__value">{{ row.value }}</span>
      <span
        v-if="row.before !== null"
        class="chart-tooltip__before"
        :title="compareLabel"
      >{{ row.before }}</span>
    </div>
  </div>
</template>
