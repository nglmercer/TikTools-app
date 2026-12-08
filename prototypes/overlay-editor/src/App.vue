<script setup lang="ts">
import EditorPaneDemo from './EditorPaneDemo.vue';
import VariantFrame from './VariantFrame.vue';
</script>

<template>
  <div class="page">
    <h1>Editor pane variants</h1>
    <p class="intro">Temporary mockups. Same component, three tab/layout treatments — pick one, then delete this folder.</p>
    <div class="grid">
      <VariantFrame title="B1 · Underline" note="Classic tabs. List ⇄ detail fills the pane.">
        <EditorPaneDemo variant="b1" />
      </VariantFrame>
      <VariantFrame title="B2 · Pills, stacked" note="Segmented tabs. List above, detail below, add-layer in the header.">
        <EditorPaneDemo variant="b2" />
      </VariantFrame>
      <VariantFrame title="B3 · Rail" note="Vertical tabs on the left edge. Actions at the bottom.">
        <EditorPaneDemo variant="b3" />
      </VariantFrame>
    </div>
  </div>
</template>

<style>
body { margin: 0; background: #14151d; }
.page { padding: 20px; font: 13px system-ui, sans-serif; color: #f2f3f5; }
.page h1 { font-size: 18px; margin: 0 0 4px; }
.intro { margin: 0 0 20px; color: #7d8190; }
.grid { display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start; }
</style>
