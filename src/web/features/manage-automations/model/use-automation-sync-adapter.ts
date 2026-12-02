import { computed } from 'vue';
import type { LiveAction, LiveEvent } from '../../../../automation/behavior/types.ts';
import type { SyncAdapter } from '@/entities/cloud-sync/api/sync-adapter.ts';
import { i18n } from '@/shared/i18n/i18n.ts';
import { useAutomationControls } from './use-automation-controls.ts';
import { libraryJournal } from '@/entities/rule-template/model/library-journal.ts';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import { ControlCallError } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { createAutomationSyncAdapter, type AutomationSyncKind } from './automation-sync-adapter.ts';

/** Sync adapters for the Events and Actions tabs of the automation library. */
export function useAutomationSyncAdapters(ownerProfileId?: () => string | undefined): Record<AutomationSyncKind, SyncAdapter> {
  const controls = useAutomationControls();
  const journal = libraryJournal(useControlClient());
  const capabilities = useCapabilityStore();
  const events = computed(() => controls.snapshot.value.events);
  const actions = computed(() => controls.snapshot.value.actions);
  const common = {
    loaded: () => controls.persistent.value !== null,
    read: controls.readRecord,
    remove: controls.deleteRecord,
    t: (key: string, params?: Record<string, unknown>) => i18n.global.t(key, params ?? {}),
    profilePacks: () => controls.profilePacks.value,
    host: () => controls.sourceHost.value,
    ownerProfileId,
    scoped: {
      snapshot: () => journal.snapshot.value,
      usesLibrary: () => controls.persistent.value !== false,
      supported: () => capabilities.supports('automation.library.history'),
      refreshSnapshot: () => journal.refreshSnapshot(),
      history: (input: Parameters<typeof journal.history>[0]) => journal.history(input),
      review: (input: Parameters<typeof journal.reviewScope>[0]) => journal.reviewScope(input),
      reset: async (mutation: Extract<Parameters<typeof journal.request>[0], { operation: 'reset-profile' }>) => {
        if (journal.draft.value) throw new ControlCallError('command_pending', 'Finish the reviewed library operation before resetting a profile.');
        await journal.request(mutation);
      },
    },
  };
  return {
    event: createAutomationSyncAdapter({
      ...common, kind: 'event', records: () => events.value,
      save: (record, base) => controls.saveEvent(record as LiveEvent, base),
    }),
    action: createAutomationSyncAdapter({
      ...common, kind: 'action', records: () => actions.value,
      save: (record, base) => controls.saveAction(record as LiveAction, base),
    }),
  };
}
