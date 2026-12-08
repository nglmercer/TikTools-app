<script setup lang="ts">
import { computed, ref } from 'vue';

const props = defineProps<{ variant: 'b1' | 'b2' | 'b3' }>();

interface Layer { id: string; name: string; kind: string; content: string }

const layers = ref<Layer[]>([
  { id: 'avatar', name: 'Avatar', kind: 'Avatar', content: '' },
  { id: 'usuario', name: 'Usuario', kind: 'Texto', content: '{{username}}' },
  { id: 'mensaje', name: 'Mensaje', kind: 'Texto', content: '{{message}}' },
]);
const tab = ref<'capas' | 'props'>('capas');
const selectedId = ref('mensaje');
const detail = ref(false);
const selected = computed(() => layers.value.find((layer) => layer.id === selectedId.value) ?? null);

function pick(id: string): void {
  selectedId.value = id;
  detail.value = true;
}

function removeSelected(): void {
  layers.value = layers.value.filter((layer) => layer.id !== selectedId.value);
  selectedId.value = layers.value[0]?.id ?? '';
  detail.value = false;
}

function insertToken(): void {
  if (selected.value) selected.value.content = `${selected.value.content} {{name}}`;
}
</script>

<template>
  <div class="demo" :class="`demo--${props.variant}`">
    <div class="demo__head">
      <button v-if="props.variant === 'b2'" type="button" class="btn" @click="tab = 'capas'">+ Añadir capa</button>
      <span class="demo__status">Diseño guardado</span>
      <span aria-hidden="true">›</span>
    </div>

    <div class="demo__main">
      <div class="tabs" :class="`tabs--${props.variant}`" role="tablist" aria-label="Panel del editor">
        <button
          type="button" role="tab" class="tab"
          :aria-selected="tab === 'capas'" @click="tab = 'capas'"
        >Capas</button>
        <button
          type="button" role="tab" class="tab"
          :aria-selected="tab === 'props'" @click="tab = 'props'"
        >Propiedades</button>
      </div>

      <div class="demo__content">
        <template v-if="tab === 'props'">
          <p class="demo__label">Fondo</p>
          <input class="input" type="text" value="#16161d">
          <p class="demo__label">Opacidad</p>
          <input type="range" min="0" max="100" value="100" class="range">
        </template>

        <template v-else-if="props.variant === 'b2'">
          <div class="zone zone--list">
            <button
              v-for="layer in layers" :key="layer.id" type="button"
              class="row" :aria-selected="layer.id === selectedId"
              @click="selectedId = layer.id"
            >
              <span class="row__name">{{ layer.name }}</span>
              <span class="row__kind">{{ layer.kind }}</span>
            </button>
          </div>
          <div class="divider" aria-hidden="true"><span /></div>
          <div class="zone">
            <template v-if="selected">
              <p class="demo__label">Nombre</p>
              <input v-model="selected.name" class="input" type="text">
              <p class="demo__label">Contenido</p>
              <textarea v-model="selected.content" class="input" rows="3" />
              <button type="button" class="btn btn--ghost" @click="insertToken">+ Insertar valor</button>
            </template>
          </div>
        </template>

        <template v-else>
          <div class="toolbar">
            <button v-if="detail" type="button" class="btn btn--ghost" @click="detail = false">‹ Atrás</button>
            <button v-else type="button" class="btn">+ Añadir capa</button>
            <span class="spacer" />
            <button type="button" class="icon-btn icon-btn--danger" aria-label="Eliminar capa" @click="removeSelected">🗑</button>
          </div>
          <div v-if="detail && selected">
            <p class="demo__label">Nombre</p>
            <input v-model="selected.name" class="input" type="text">
            <p class="demo__label">Contenido</p>
            <textarea v-model="selected.content" class="input" rows="3" />
            <button type="button" class="btn btn--ghost" @click="insertToken">+ Insertar valor</button>
          </div>
          <div v-else>
            <button
              v-for="layer in layers" :key="layer.id" type="button"
              class="row" :aria-selected="layer.id === selectedId"
              @click="pick(layer.id)"
            >
              <span class="row__name">{{ layer.name }}</span>
              <span class="row__kind">{{ layer.kind }}</span>
            </button>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.demo {
  display: flex; flex-direction: column;
  width: 340px; height: 480px;
  border: 1px solid #30333c; border-radius: 6px;
  background: #25272f; color: #f2f3f5;
  font: 13px system-ui, sans-serif; overflow: hidden;
}
.demo__head { display: flex; align-items: center; gap: 8px; padding: 10px 12px 0; }
.demo__status { flex: 1; color: #3ea95a; font-size: 12px; }
.demo__main { display: flex; flex: 1; flex-direction: column; min-height: 0; }
.demo--b3 .demo__main { flex-direction: row; }
.demo__content { display: flex; flex: 1; flex-direction: column; min-height: 0; overflow-y: auto; padding: 12px; }
.demo__label { margin: 10px 0 4px; color: #a3a7b3; font-size: 12px; }
.btn { height: 26px; padding: 0 10px; border: 1px solid #3f4350; border-radius: 4px; background: #2b2e37; color: #f2f3f5; font: inherit; font-size: 12px; cursor: pointer; }
.btn:hover { background: #353844; }
.btn--ghost { border-color: transparent; background: transparent; color: #a3a7b3; }
.btn--ghost:hover { background: #353844; color: #f2f3f5; }
.icon-btn { width: 22px; height: 22px; border: 0; border-radius: 4px; background: transparent; cursor: pointer; font-size: 12px; }
.icon-btn--danger:hover { color: #d9464d; background: rgb(200 56 63 / 14%); }
.input { width: 100%; box-sizing: border-box; padding: 6px 8px; border: 1px solid #3f4350; border-radius: 4px; background: #2b2e37; color: #f2f3f5; font: inherit; }
.range { width: 100%; accent-color: #2a4ab4; }
.toolbar { display: flex; align-items: center; gap: 4px; padding-bottom: 10px; }
.spacer { flex: 1; }
.row { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 32px; padding: 4px 8px; border: 1px solid transparent; border-radius: 2px; background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer; }
.row:hover { background: #2a2d36; }
.row[aria-selected='true'] { border-color: #5677e0; }
.row__name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.row__kind { color: #7d8190; font-size: 12px; }
.zone { flex: 1; min-height: 0; overflow-y: auto; }
.zone--list { border-bottom: 1px solid #30333c; padding-bottom: 8px; }
.divider { display: flex; flex: none; align-items: center; justify-content: center; height: 14px; }
.divider span { width: 48px; height: 4px; border-radius: 999px; background: #3f4350; }
.tabs { display: flex; flex: none; }
.tab { font: inherit; cursor: pointer; }
.tabs--b1 { align-items: flex-end; gap: 2px; padding: 8px 12px 0; border-bottom: 1px solid #30333c; }
.tabs--b1 .tab { height: 26px; padding: 0 12px; border: 1px solid transparent; border-bottom: 0; border-radius: 4px 4px 0 0; background: transparent; color: #a3a7b3; }
.tabs--b1 .tab[aria-selected='true'] { border-color: #30333c; background: #2d3039; color: #f2f3f5; box-shadow: inset 0 -2px #2a4ab4; }
.tabs--b2 { gap: 3px; margin: 10px 12px 0; padding: 3px; border: 1px solid #3f4350; border-radius: 6px; background: #2c2f38; }
.tabs--b2 .tab { flex: 1; min-height: 36px; border: 0; border-radius: 4px; background: transparent; color: #a3a7b3; font-size: 14px; }
.tabs--b2 .tab[aria-selected='true'] { background: #2a4ab4; color: #fff; }
.tabs--b3 { flex-direction: column; gap: 4px; padding: 12px 6px; border-right: 1px solid #30333c; }
.tabs--b3 .tab { min-height: 36px; padding: 0 12px; border: 1px solid transparent; border-radius: 4px; background: transparent; color: #a3a7b3; text-align: left; }
.tabs--b3 .tab[aria-selected='true'] { background: #2a4ab4; color: #fff; }
</style>
