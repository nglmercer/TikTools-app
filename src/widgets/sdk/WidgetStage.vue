<script setup lang="ts">
import type { GatewayStatus } from '../shared/gateway-client.ts';
withDefaults(defineProps<{ align?: 'center' | 'bottom'; debug: boolean; status: GatewayStatus }>(), { align: 'center' });
</script>

<template>
  <div
    class="widget-stage flex h-full w-full items-center justify-center font-sans pointer-events-none select-none"
    :class="{ 'is-bottom': align === 'bottom' }"
  >
    <slot />
    <div
      v-if="debug"
      class="widget-debug-status absolute bottom-2 left-2 rounded-md bg-black/60 px-2 py-1 font-mono text-[length:11px] text-[#8b8b96]"
    >gateway: {{ status }}</div>
  </div>
</template>

<style scoped>
.widget-stage.is-bottom { align-items: flex-end; }
</style>
