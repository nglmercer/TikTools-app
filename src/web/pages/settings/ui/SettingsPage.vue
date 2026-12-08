<script setup lang="ts">
import { computed, markRaw, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { useRoute, useRouter } from 'vue-router';
import { useLocaleStore } from '@/shared/i18n/locale-store.ts';
import CloudAccountEditor from '@/features/cloud-account/ui/CloudAccountEditor.vue';
import AppUpdater from '@/features/app-updater/ui/AppUpdater.vue';
import LanguageSelect from '@/features/change-language/ui/LanguageSelect.vue';
import type { Locale } from '@/shared/i18n/i18n.ts';
import SettingsRow from '@/shared/ui/settings-row/SettingsRow.vue';
import BaseGroupBox from '@/shared/ui/group-box/BaseGroupBox.vue';
import IconGear from '@/shared/ui/icon/icons/IconGear.vue';
import IconGlobe from '@/shared/ui/icon/icons/IconGlobe.vue';
import ReviewModeSetting from '@/features/review-shared/ui/ReviewModeSetting.vue';
import BaseTabs from '@/shared/ui/tabs/BaseTabs.vue';

/**
 * Settings keeps what belongs to the application itself. Plugin preferences, overlays, webhooks,
 * variables and cloud documents live in the area they configure.
 */
type SettingsSection = 'general' | 'account';

const sections: ReadonlyArray<{ id: SettingsSection; icon: Component }> = [
  { id: 'general', icon: markRaw(IconGear) },
  { id: 'account', icon: markRaw(IconGlobe) },
];

const { t } = useI18n();
const route = useRoute();
const router = useRouter();
const localeStore = useLocaleStore();

const tabs = computed(() => sections.map((entry) => ({ value: entry.id, label: t(`settingsLayout.labels.${entry.id}`), icon: entry.icon })));

// An unknown (or moved) section lands on General; the router redirects the links of moved areas.
const section = computed<SettingsSection>({
  get: () => sections.find((entry) => entry.id === String(route.query.section ?? ''))?.id ?? 'general',
  set: (value) => void router.replace({ query: { ...route.query, section: value } }),
});

const locale = computed<Locale>({
  get: () => localeStore.locale,
  set: (value) => void localeStore.setLocale(value),
});
</script>

<template>
  <div class="settings-page" data-guide-scope="settings">
    <BaseTabs
      v-model="section"
      data-guide="settings-sections"
      class="settings-page__tabs"
      :tabs="tabs"
    >
      <section
        class="settings-page__content"
        :class="{ 'settings-page__content--wide': section === 'account' }"
        :aria-label="t(`settingsLayout.labels.${section}`)"
      >
        <template v-if="section === 'general'">
          <BaseGroupBox data-guide="settings-language" :title="t('settings.language.group')">
            <SettingsRow
              for="settings-language"
              :label="t('settings.language.label')"
            >
              <LanguageSelect
                id="settings-language"
                v-model="locale"
                class="settings-page__control"
              />
            </SettingsRow>
          </BaseGroupBox>
          <BaseGroupBox data-guide="settings-review" :title="t('settingsLayout.resolution.group')">
            <SettingsRow
              for="settings-review-mode"
              :label="t('settingsLayout.resolution.label')"
              :description="t('settingsLayout.resolution.hint')"
            >
              <ReviewModeSetting id="settings-review-mode" />
            </SettingsRow>
          </BaseGroupBox>
          <AppUpdater data-guide="settings-updater" />
        </template>
        <template v-else-if="section === 'account'">
          <CloudAccountEditor />
        </template>
      </section>
    </BaseTabs>
  </div>
</template>
