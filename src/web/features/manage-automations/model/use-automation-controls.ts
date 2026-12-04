import { storeToRefs } from 'pinia';
import { computed } from 'vue';
import type { JsonObject } from '../../../../automation/types.ts';
import { useLiveFeedStore } from '@/entities/live-event/model/live-feed-store.ts';
import { usePluginsStore } from '@/entities/plugin/model/plugins-store.ts';
import { useRuleProfilesStore } from '@/entities/rule-template/model/rule-profiles-store.ts';
import { useRuleTemplatesStore } from '@/entities/rule-template/model/rule-templates-store.ts';
import { useGlobalsStore } from '@/entities/runtime-global/model/globals-store.ts';
import { useNavigationStore } from '@/shared/model/navigation-store.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';

export function useAutomationControls() {
  const automation = useAutomationStore();
  const plugins = usePluginsStore();
  const templates = useRuleTemplatesStore();
  const profiles = useRuleProfilesStore();
  const navigation = useNavigationStore();
  const state = storeToRefs(automation);
  const pluginRefs = storeToRefs(plugins);
  const templateRefs = storeToRefs(templates);
  const profileRefs = storeToRefs(profiles);
  const liveFeed = useLiveFeedStore();
  const { globals } = storeToRefs(useGlobalsStore());

  return {
    snapshot: computed(() => automation.behavior),
    runs: computed(() => automation.behaviorRuns),
    testRuns: computed(() => automation.behaviorTestRuns),
    error: state.behaviorError,
    persistent: state.persistent,
    sourceHost: state.sourceHost,
    revisionFor: automation.revisionFor,
    readRecord: automation.readRecord,
    deleteRecord: profiles.deleteRecord,
    setRecordEnabled: automation.setRecordEnabled,
    gifts: computed(() => liveFeed.giftCatalog),
    globals,
    hotkeyStatus: computed(() => automation.hotkeyStatus),
    lastHotkeyEvent: computed(() => automation.lastHotkeyEvent),
    hotkeyAccessPending: state.hotkeyAccessPending,
    actionOptions: pluginRefs.actionOptions,
    actionOptionErrors: pluginRefs.actionOptionErrors,
    customTemplates: computed(() => templates.custom),
    templateError: templateRefs.error,
    profilePacks: computed(() => profiles.packs),
    activeProfileId: profileRefs.activeId,
    profileError: profileRefs.error,
    profileLoading: profileRefs.loading,
    profileNotice: profileRefs.notice,
    openMediaPicker: plugins.openMediaPicker,
    openPlugins: () => navigation.open('plugins'),
    requestHotkeyAccess: automation.handleRequestHotkeyAccess,
    saveAction: profiles.saveAction,
    deleteAction: profiles.deleteAction,
    setActionEnabled: automation.handleSetActionEnabled,
    testAction: automation.handleTestAction,
    saveEvent: profiles.saveEvent,
    deleteEvent: profiles.deleteEvent,
    setEventEnabled: automation.handleSetEventEnabled,
    testEvent: automation.handleTestEvent,
    fireEvent: automation.handleFireEvent,
    loadOptions: (source: string, refresh: boolean, context?: JsonObject) =>
      plugins.handleGetActionOptions(source, refresh, undefined, context),
    applyTemplate: automation.handleApplyRuleTemplate,
    loadCustomTemplates: templates.loadCustom,
    importTemplates: templates.importTemplates,
    deleteCustomTemplate: templates.deleteCustom,
    applyProfile: profiles.applyProfile,
    switchProfile: profiles.switchProfile,
    createProfile: profiles.createProfile,
    deleteProfile: profiles.deleteProfile,
    renameProfile: profiles.renameProfile,
    duplicateProfile: profiles.duplicateProfile,
    exportProfile: profiles.exportProfile,
    loadProfiles: profiles.loadProfiles,
  };
}

export type AutomationControls = ReturnType<typeof useAutomationControls>;
