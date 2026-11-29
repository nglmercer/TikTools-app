<template>
  <div class="field-row">
    <slot />
  </div>
</template>

<style scoped>
.field-row { display: flex; flex-wrap: wrap; align-items: end; gap: var(--space-3); }
.field-row > :deep(:where(.base-form-row)) { flex: 1; min-width: min(140px, 100%); }
</style>
