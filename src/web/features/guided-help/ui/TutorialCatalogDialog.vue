<script setup lang="ts">
import { inject, nextTick } from 'vue';
import { useI18n } from 'vue-i18n';
import { routerKey } from 'vue-router';
import { localizedText } from '@/shared/i18n/i18n.ts';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseDialog from '@/shared/ui/dialog/BaseDialog.vue';
import IconSearch from '@/shared/ui/icon/icons/IconSearch.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import { startDynamicTour, startTour } from '../model/coordinator.ts';
import { requestPluginTour } from '@/entities/plugin/api/plugin-webview-host.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';
import { storeToRefs } from 'pinia';
import { tourRegistry } from '../model/registry.ts';
import { automationActionExampleType, type TourRequirementSnapshot } from '../model/tour-requirements.ts';
import type { TutorialCategory, TutorialTag } from '../model/tutorial-catalog.ts';
import { useTutorialCatalog } from '../model/use-tutorial-catalog.ts';
import type { TourCapabilities, TourTaskState } from '../model/types.ts';
import TutorialCatalogHome from './tutorial-catalog/TutorialCatalogHome.vue';
import TutorialCategoryScreen from './tutorial-catalog/TutorialCategoryScreen.vue';
import TutorialDetailScreen from './tutorial-catalog/TutorialDetailScreen.vue';
import TutorialWizardNav from './tutorial-catalog/TutorialWizardNav.vue';

const props = withDefaults(defineProps<{
  capabilities?: TourCapabilities;
  taskState?: TourTaskState | (() => TourTaskState);
  /** False when another modal must stay open (e.g. the library review): read steps only. */
  startable?: boolean;
  initialCategory?: TutorialCategory;
  /** Optional topic preselection inside the initial category (for automation tabs: events/actions/variables). */
  initialTag?: TutorialTag;
  /** Restrict the catalog to a caller's offerings (the demo has no account/backup tour). */
  tours?: readonly string[];
  /** Preselect the entry recommended for the reader's current section. */
  initialTour?: string;
  /** Delegate launching, e.g. so the demo can prepare the matching scenario first. */
  onLaunch?: (id: string) => void;
  /** Same-origin interactive preview URL supplied by hosts that bundle the demo. */
  previewUrl?: (id: string) => string;
  /** Explicit host account state. Undefined leaves availability filtering to the host's tour allow-list. */
  signedIn?: boolean;
  /** Automation body used to evaluate example-record requirements. Undefined is read-only/delegated catalog use, not proof that examples exist. */
  automationSnapshot?: TourRequirementSnapshot;
}>(), {
  capabilities: undefined,
  taskState: undefined,
  startable: true,
  initialCategory: undefined,
  initialTag: undefined,
  tours: undefined,
  initialTour: undefined,
  onLaunch: undefined,
  previewUrl: undefined,
  signedIn: undefined,
  automationSnapshot: undefined,
});

const open = defineModel<boolean>('open', { default: false });
const { t } = useI18n();
const { pluginUis } = storeToRefs(useAutomationStore());
const router = inject(routerKey, null);
const {
  query,
  screen,
  activeFilter,
  tourLocale,
  selected,
  category,
  categories,
  selectOptions,
  showFilterSelect,
  activeTag,
  visibleCategoryCount,
  searching,
  searchResults,
  dynamicGuide,
  webviewGuide,
  openCategory,
  chooseFilter,
  openTutorial,
  navigateWizard,
  backToCategory,
} = useTutorialCatalog(props, open);

function prepareRequirement(id: string): void {
  if (dynamicGuide(id)) {
    if (!router) return;
    open.value = false;
    void router.push('/plugins');
    return;
  }
  const definition = Object.hasOwn(tourRegistry, id) ? tourRegistry[id as keyof typeof tourRegistry] : undefined;
  const requirement = definition?.requirements?.automationActionExample ?? definition?.requirements?.automationActionType;
  const type = requirement && props.automationSnapshot ? automationActionExampleType(requirement, props.automationSnapshot) : undefined;
  const createAction = type ? localizedText(type.title) : requirement?.typeId ?? requirement?.tag;
  if (!createAction || !router) return;
  open.value = false;
  void router.push({ path: '/automations', query: { createAction } });
}

async function launch(id: string): Promise<void> {
  open.value = false;
  // The coordinator refuses to run while a modal dialog is open, so let
  // BaseDialog close (post-flush watch) before starting the driver.js session.
  await nextTick();
  if (props.onLaunch) { props.onLaunch(id); return; }
  // Webview plugin tours run inside the sandboxed frame where driver.js
  // cannot reach: navigate to the plugin page and push the start through
  // the broker; the frame's own engine draws the spotlight.
  const webview = webviewGuide(id);
  if (webview && router) {
    const { pluginId, tourId } = webview;
    const ui = pluginUis.value.find((candidateUi) => candidateUi.pluginId === pluginId);
    const pageId = ui?.pages[0]?.id;
    requestPluginTour(pluginId, tourId);
    if (pageId) void router.push(`/plugins/${pluginId}/${pageId}`);
    return;
  }
  const pluginGuide = dynamicGuide(id);
  if (pluginGuide) {
    startDynamicTour(pluginGuide.dynamic, {
      router: router ?? undefined,
      locale: tourLocale.value,
      capabilities: props.capabilities,
      signedIn: props.signedIn,
      automationSnapshot: () => props.automationSnapshot,
      taskState: () => (typeof props.taskState === 'function' ? props.taskState() : props.taskState) ?? {},
    });
    return;
  }
  startTour(id, {
    router: router ?? undefined,
    locale: tourLocale.value,
    capabilities: props.capabilities,
    signedIn: props.signedIn,
    automationSnapshot: () => props.automationSnapshot,
    taskState: () => (typeof props.taskState === 'function' ? props.taskState() : props.taskState) ?? {},
  });
}
</script>

<template>
  <BaseDialog
    v-model:open="open"
    :title="t('guides.catalog.title')"
    :width="980"
    class="tutorial-catalog"
  >
    <div class="tutorial-catalog__masthead">
      <TutorialWizardNav
        :screen="screen"
        :category-label="screen === 'catalog' ? undefined : category?.label"
        :category-icon="screen === 'catalog' ? undefined : category?.icon"
        :category-count="screen === 'catalog' ? undefined : visibleCategoryCount"
        @navigate="navigateWizard"
      />
      <div class="tutorial-catalog__filters">
        <BaseTextField
          v-model="query"
          class="tutorial-catalog__search"
          type="search"
          :placeholder="t('guides.catalog.search')"
          :aria-label="t('guides.catalog.search')"
        >
          <template #prefix>
            <IconSearch />
          </template>
        </BaseTextField>
        <BaseComboBox
          v-if="showFilterSelect"
          v-model="activeFilter"
          class="tutorial-catalog__category-select"
          :options="selectOptions"
          :aria-label="t('guides.catalog.tagsLabel')"
          @update:model-value="chooseFilter"
        />
      </div>
    </div>

    <TutorialCatalogHome
      v-if="screen === 'catalog'"
      :categories="categories"
      :searching="searching"
      :results="searchResults"
      @open-category="openCategory"
      @open-tutorial="openTutorial"
    />
    <TutorialCategoryScreen
      v-else-if="screen === 'category' && category"
      :category="category"
      :active-tag="activeTag"
      @open-tutorial="openTutorial"
    />
    <TutorialDetailScreen
      v-else-if="screen === 'detail' && selected"
      :key="selected.id"
      :entry="selected"
      :startable="startable"
      :preview-url="props.previewUrl"
      :category-label="category?.label"
      @back="backToCategory"
      @start="launch"
      @prepare-requirement="prepareRequirement"
    />
  </BaseDialog>
</template>

<style src="./tutorial-catalog/tutorial-catalog.css"></style>
