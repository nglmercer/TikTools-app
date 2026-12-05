<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import type { NavigationSection } from '../model/navigation-types.ts';

withDefaults(
  defineProps<{
    sections: readonly NavigationSection[];
    collapsed?: boolean;
  }>(),
  { collapsed: false },
);

const { t } = useI18n();
</script>

<template>
  <nav
    class="app-navigation"
    :class="{ 'app-navigation--collapsed': collapsed }"
    :aria-label="t('navigation.label')"
  >
    <section
      v-for="section in sections"
      :key="section.id"
      class="app-navigation__section"
      :aria-labelledby="`navigation-${section.id}`"
    >
      <h2
        :id="`navigation-${section.id}`"
        class="app-navigation__heading"
      >
        {{ section.label }}
      </h2>
      <ul class="app-navigation__list">
        <li
          v-for="item in section.items"
          :key="item.id"
        >
          <RouterLink
            class="app-navigation__link"
            exact-active-class="app-navigation__link--active"
            :to="item.to"
            :aria-label="collapsed ? item.label : undefined"
            :title="collapsed ? item.label : undefined"
          >
            <component
              :is="item.icon"
              class="app-navigation__icon"
            />
            <span
              v-if="!collapsed"
              class="app-navigation__label"
            >{{ item.label }}</span>
          </RouterLink>
        </li>
      </ul>
    </section>
  </nav>
</template>
