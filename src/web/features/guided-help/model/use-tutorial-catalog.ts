import { computed, nextTick, onScopeDispose, ref, watch, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { isLocale } from '@/shared/i18n/supported-locales.ts';
import IconRows from '@/shared/ui/icon/icons/IconRows.vue';
import type { TutorialCatalogScreen, TutorialCategorySummary } from './tutorial-catalog-types.ts';
import { tourRegistry } from './registry.ts';
import { automationActionExampleAvailable, automationActionTypeAvailable, type TourRequirementSnapshot } from './tour-requirements.ts';
import { pluginGuideCatalogItems, type PluginGuideCatalogItem } from './plugin-guides.ts';
import { allPluginGuides, watchPluginGuides } from '@/entities/plugin/api/plugin-webview-host.ts';
import {
  categoryIcons,
  tagIcons,
  tutorialCard,
  tutorialCategories,
  tutorialEntries,
  tutorialSteps,
  tutorialTags,
  tutorialIcon,
  type LocalizedTutorialEntry,
  type TutorialCategory,
  type TutorialTag,
} from './tutorial-catalog.ts';
import type { TourLocale } from './types.ts';

export type CatalogFilter = 'all' | TutorialCategory | TutorialTag;

/** The props of the catalog dialog that decide which tutorials exist and what is preselected. */
export interface TutorialCatalogOptions {
  /** Restrict the catalog to a caller's offerings (the demo has no account/backup tour). */
  tours?: readonly string[];
  /** Explicit host account state. Undefined leaves availability filtering to the host's tour allow-list. */
  signedIn?: boolean;
  /** Automation body used to evaluate example-record requirements. */
  automationSnapshot?: TourRequirementSnapshot;
  initialCategory?: TutorialCategory;
  initialTag?: TutorialTag;
  initialTour?: string;
}

/**
 * Filtering and selection behind the tutorial catalog dialog: which tutorials are offered, the
 * catalog / category / detail screen the reader is on, the search query and the tag filter.
 * `open` is the dialog's open state; every opening resets the reader to the preselection.
 */
export function useTutorialCatalog(props: Readonly<TutorialCatalogOptions>, open: Ref<boolean>) {
  const { t, locale } = useI18n();
  const query = ref('');
  const initialEntry = props.initialTour ? tutorialEntries.find((entry) => entry.id === props.initialTour) : undefined;
  const initialCategory = props.initialCategory ?? initialEntry?.category ?? tutorialCategories[0];
  const currentCategory = ref<TutorialCategory>(initialCategory);
  const activeFilter = ref<CatalogFilter>(props.initialTag ?? 'all');
  const selectedId = ref<string | null>(props.initialTour ?? null);
  const screen = ref<TutorialCatalogScreen>(props.initialTour ? 'detail' : props.initialCategory ? 'category' : 'catalog');
  const tourLocale = computed<TourLocale>(() => isLocale(locale.value) ? locale.value : 'en');

  const text = (key: string): string => String(t(key));
  const isCategory = (value: CatalogFilter): value is TutorialCategory => (tutorialCategories as readonly string[]).includes(value);
  const isTag = (value: CatalogFilter): value is TutorialTag => (tutorialTags as readonly string[]).includes(value);
  const allowedTours = computed(() => props.tours ? new Set<string>(props.tours) : null);
  const accountAvailable = (id: string): boolean => {
    const definition = Object.hasOwn(tourRegistry, id) ? tourRegistry[id as keyof typeof tourRegistry] : undefined;
    return props.signedIn === undefined || definition?.availability?.account !== 'signed-in' || props.signedIn;
  };
  const requirementsMet = (id: string): boolean | undefined => {
    const definition = Object.hasOwn(tourRegistry, id) ? tourRegistry[id as keyof typeof tourRegistry] : undefined;
    const example = definition?.requirements?.automationActionExample;
    const type = definition?.requirements?.automationActionType;
    if (!example && !type) return true;
    if (!props.automationSnapshot) return undefined;
    return (!type || automationActionTypeAvailable(type, props.automationSnapshot)) &&
      (!example || automationActionExampleAvailable(example, props.automationSnapshot));
  };
  const dynamicGuides = computed<PluginGuideCatalogItem[]>(() => {
    // localizedText reads the global locale; depend on tourLocale explicitly so
    // plugin cards and steps refresh with the rest of the catalog.
    void tourLocale.value;
    return pluginGuideCatalogItems(props.automationSnapshot);
  });
  const dynamicGuide = (id: string): PluginGuideCatalogItem | undefined => dynamicGuides.value.find((guide) => guide.id === id);
  const webviewGuide = (id: string): { pluginId: string; tourId: string } | undefined =>
    tutorials.value.find((entry) => entry.id === id)?.webviewTour;
  // Webview plugin tours announced over the broker: plain Map, so a version
  // counter makes the catalog reactive to announcements and locale-driven
  // re-announcements.
  const announcedVersion = ref(0);
  const unwatchAnnounced = watchPluginGuides(() => {
    announcedVersion.value += 1;
  });
  onScopeDispose(unwatchAnnounced);
  const webviewGuides = computed(() => {
    void announcedVersion.value;
    const entries: { pluginId: string; tourId: string; title: string; description: string; steps: number }[] = [];
    for (const [pluginId, guides] of allPluginGuides()) {
      for (const guide of guides) {
        entries.push({ pluginId, tourId: guide.id, title: guide.title, description: guide.description, steps: guide.steps });
      }
    }
    return entries;
  });
  const tutorials = computed<LocalizedTutorialEntry[]>(() => [
    ...tutorialEntries
      .filter((entry) => (!allowedTours.value || allowedTours.value.has(entry.id)) && accountAvailable(entry.id))
      .filter((entry) => entry.id !== 'automationActionTts' || !dynamicGuides.value.some((guide) => {
        const type = props.automationSnapshot?.actionTypes.find((candidate) => candidate.id === guide.actionType);
        return type?.tag === 'tts';
      }))
      .map((entry) => ({
        ...entry,
        title: tutorialCard(tourLocale.value, entry.id).title,
        description: tutorialCard(tourLocale.value, entry.id).description,
        steps: tutorialSteps(tourLocale.value, entry.id),
        requirementsMet: requirementsMet(entry.id),
      })),
    ...dynamicGuides.value
      .filter((guide) => !allowedTours.value || allowedTours.value.has(guide.id))
      .map((guide) => ({
        id: guide.id,
        category: 'automations' as const,
        tags: ['actions' as const],
        icon: tutorialIcon(guide.icon),
        overview: false,
        title: guide.title,
        description: guide.description,
        steps: guide.steps,
        requirementsMet: guide.requirementsMet,
        definition: guide.dynamic.definition,
        dynamicTour: guide.dynamic,
      })),
    ...webviewGuides.value.map((guide) => ({
      id: `webview:${guide.pluginId}:${guide.tourId}`,
      category: 'plugins' as const,
      tags: ['plugins' as const],
      icon: categoryIcons.plugins,
      overview: false,
      title: guide.title,
      description: guide.description,
      steps: Array.from({ length: guide.steps }, (_, index) => ({ id: `s${index}`, title: `${index + 1}`, description: '' })),
      requirementsMet: true as boolean | undefined,
      webviewTour: { pluginId: guide.pluginId, tourId: guide.tourId },
    })),
  ]);

  const visibleCategories = computed(() => tutorialCategories
    .filter((category) => tutorials.value.some((entry) => entry.category === category)));
  const categories = computed<readonly TutorialCategorySummary[]>(() => visibleCategories.value.map((id) => {
    const entries = tutorials.value.filter((entry) => entry.category === id);
    return {
      id,
      label: text(`guides.catalog.tags.${id}`),
      icon: categoryIcons[id],
      count: entries.length,
      entries,
    };
  }));
  const category = computed(() => categories.value.find((item) => item.id === currentCategory.value) ?? categories.value[0] ?? null);
  const categoryTags = computed<readonly TutorialTag[]>(() => {
    if (!category.value) return [];
    const present = new Set(category.value.entries.flatMap((entry) => [...entry.tags]));
    return tutorialTags.filter((tag) => present.has(tag));
  });
  const selectOptions = computed(() => {
    const all = { value: 'all' as CatalogFilter, label: text('guides.catalog.allTags'), icon: IconRows };
    if (screen.value === 'catalog') {
      return [all, ...visibleCategories.value.map((id) => ({
        value: id as CatalogFilter,
        label: text(`guides.catalog.tags.${id}`),
        icon: categoryIcons[id],
      }))];
    }
    return [all, ...categoryTags.value.map((tag) => ({
      value: tag as CatalogFilter,
      label: text(`guides.catalog.tags.${tag}`),
      icon: tagIcons[tag],
    }))];
  });
  const showFilterSelect = computed(() => screen.value === 'catalog' || categoryTags.value.length > 1);
  const activeTag = computed<'all' | TutorialTag>(() => activeFilter.value !== 'all' && isTag(activeFilter.value) ? activeFilter.value : 'all');
  const visibleCategoryCount = computed(() => {
    const entries = category.value?.entries ?? [];
    return activeTag.value === 'all' ? entries.length : entries.filter((entry) => entry.tags.includes(activeTag.value as TutorialTag)).length;
  });

  const searching = computed(() => query.value.trim().length > 0);
  const searchResults = computed(() => {
    const needle = query.value.trim().toLocaleLowerCase();
    if (!needle) return [];
    return tutorials.value.filter((entry) => [
      entry.title,
      entry.description,
      text(`guides.catalog.tags.${entry.category}`),
      ...entry.tags.map((tag) => text(`guides.catalog.tags.${tag}`)),
    ].join(' ').toLocaleLowerCase().includes(needle));
  });

  const selected = computed(() => tutorials.value.find((entry) => entry.id === selectedId.value) ?? null);

  function focusDetail(): void {
    void nextTick().then(() => {
      document.querySelector<HTMLElement>('dialog[open] .tutorial-catalog__detail')?.focus({ preventScroll: true });
    });
  }
  function focusTutorialCard(id: string): void {
    void nextTick().then(() => {
      document.querySelector<HTMLElement>(`dialog[open] [data-tutorial-id="${id}"]`)?.focus({ preventScroll: true });
    });
  }

  function tagForCategory(id: TutorialCategory, preferred: 'all' | TutorialTag = 'all'): 'all' | TutorialTag {
    if (preferred === 'all') return 'all';
    const entries = tutorials.value.filter((entry) => entry.category === id);
    return entries.some((entry) => entry.tags.includes(preferred)) ? preferred : 'all';
  }
  function openCategory(id: TutorialCategory, preferredTag: 'all' | TutorialTag = 'all'): void {
    query.value = '';
    selectedId.value = null;
    currentCategory.value = id;
    activeFilter.value = tagForCategory(id, preferredTag);
    screen.value = 'category';
  }
  function chooseFilter(value: CatalogFilter | undefined): void {
    if (!value) return;
    query.value = '';
    if (screen.value === 'catalog') {
      if (value !== 'all' && isCategory(value)) openCategory(value);
      return;
    }
    if (value !== 'all' && !isTag(value)) return;
    activeFilter.value = value;
    if (screen.value === 'detail') {
      selectedId.value = null;
      screen.value = 'category';
    }
  }
  function openTutorial(id: string): void {
    const entry = tutorials.value.find((item) => item.id === id);
    if (!entry) return;
    currentCategory.value = entry.category;
    if (activeFilter.value !== 'all' && (!isTag(activeFilter.value) || !entry.tags.includes(activeFilter.value))) activeFilter.value = 'all';
    query.value = '';
    selectedId.value = id;
    screen.value = 'detail';
    focusDetail();
  }
  function navigateWizard(target: 'catalog' | 'category'): void {
    const focusId = target === 'category' ? selectedId.value : null;
    selectedId.value = null;
    screen.value = target === 'category' && category.value ? 'category' : 'catalog';
    if (screen.value === 'catalog') activeFilter.value = 'all';
    if (focusId) focusTutorialCard(focusId);
  }
  function backToCategory(): void {
    const focusId = selectedId.value;
    selectedId.value = null;
    screen.value = category.value ? 'category' : 'catalog';
    if (focusId) focusTutorialCard(focusId);
  }

  watch(visibleCategories, (visible) => {
    if (!(visible as readonly TutorialCategory[]).includes(currentCategory.value)) currentCategory.value = visible[0] ?? tutorialCategories[0];
  }, { immediate: true });
  watch(query, (value) => {
    if (value.trim()) {
      activeFilter.value = 'all';
      screen.value = 'catalog';
    }
  });
  watch(open, (isOpen) => {
    if (isOpen) {
      query.value = '';
      selectedId.value = props.initialTour ?? null;
      const entry = props.initialTour ? tutorialEntries.find((item) => item.id === props.initialTour) : undefined;
      const selectedCategory = props.initialCategory ?? entry?.category;
      currentCategory.value = selectedCategory ?? visibleCategories.value[0] ?? tutorialCategories[0];
      activeFilter.value = selectedCategory ? tagForCategory(selectedCategory, props.initialTag ?? 'all') : 'all';
      screen.value = props.initialTour ? 'detail' : props.initialCategory ? 'category' : 'catalog';
    } else {
      query.value = '';
      activeFilter.value = 'all';
      selectedId.value = null;
      screen.value = 'catalog';
    }
  });

  return {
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
  };
}
