<script setup lang="ts">
import { computed, defineAsyncComponent, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseDisclosure from '@/shared/ui/disclosure/BaseDisclosure.vue';
import { exampleText, familyTitle } from '../../../../docs/examples/text.ts';
import { catalogCopy } from './copy.ts';
import { demoLocales, demoRoute, type DemoLocale } from '../scenarios.ts';
const examples = import.meta.glob('../../../../docs/examples/*.vue');
const components = Object.fromEntries(Object.entries(examples).map(([path, loader]) => [(path.split('/').at(-1) ?? '').replace('.vue', ''), defineAsyncComponent(loader as Parameters<typeof defineAsyncComponent>[0])]));
const source = import.meta.glob('../../../../docs/examples/*.vue', { query: '?raw', import: 'default', eager: true });
const route = useRoute(); const router = useRouter(); const { locale } = useI18n();
const t = computed(() => exampleText(locale.value));
const copy = computed(() => catalogCopy[demoLocales.includes(locale.value as DemoLocale) ? locale.value as DemoLocale : 'en']);
const selected = computed({ get: () => typeof route.params.family === 'string' && Object.hasOwn(components, route.params.family) ? route.params.family : 'buttons', set: (family: string) => { void router.replace(`${demoRoute.components}/${family}`); } });
const state = ref('normal');
const text = computed(() => source[`../../../../docs/examples/${selected.value}.vue`]);
const states = computed(() => ['normal', 'loading', 'empty', 'error', 'disabled', 'long', 'mobile'].map((value) => ({ value, label: ({ normal: t.value.ready, loading: t.value.loading, empty: t.value.empty, error: t.value.error, disabled: t.value.disabled, long: t.value.long, mobile: copy.value.mobile })[value] ?? value })));
const guideUrl = computed(() => new URL(`../${locale.value}/developer/components/${selected.value}.html`, location.href).href);
</script>
<template>
  <section
    class="component-catalog"
    aria-labelledby="component-catalog-title"
  >
    <header class="component-catalog__header">
      <div>
        <h1 id="component-catalog-title">
          {{ copy.title }}
        </h1>
        <p>{{ copy.description }}</p>
      </div>
      <BaseButton @click="router.push(demoRoute.feed)">
        {{ t.back }}
      </BaseButton>
    </header>
    <div class="component-catalog__toolbar">
      <label><span>{{ copy.family }}</span><BaseComboBox
        v-model="selected"
        :options="Object.keys(components).map(value => ({ value, label: familyTitle(value, locale) }))"
        :aria-label="copy.family"
      /></label>
      <label><span>{{ copy.state }}</span><BaseComboBox
        v-model="state"
        :options="states"
        :aria-label="copy.state"
      /></label>
      <a :href="guideUrl">{{ copy.guide }} ↗</a>
    </div>
    <section
      class="component-catalog__preview"
      :style="{ maxWidth: state === 'mobile' ? '360px' : '100%' }"
      :aria-label="copy.preview"
    >
      <component
        :is="components[selected]"
        :key="selected"
        :state="state"
        :locale="locale"
      />
    </section>
    <BaseDisclosure :title="copy.source">
      <pre><code>{{ text }}</code></pre>
    </BaseDisclosure>
  </section>
</template>
