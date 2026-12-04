import { defineStore } from 'pinia';
import { computed } from 'vue';
import type { LiveAction, LiveEvent } from '../../../../automation/behavior/types.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';
import type { AutomationHost, AutomationKind, AutomationRecordVersion, AutomationRevision, AutomationWriteBase } from '@/entities/automation/model/record-versions.ts';
import { ControlCallError, errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { i18n } from '@/shared/i18n/i18n.ts';
import type { AppliedRuleTemplate } from '../lib/rule-templates.ts';
import { useRuleProfiles } from './rule-profiles-state.ts';
import { DEFAULT_PROFILE_ID, instantiateProfile, parseRuleProfileImport, resolvedPacks, slugProfileId, type RuleProfile } from '../lib/rule-profiles.ts';
import { buildProfileDoc } from '../lib/profile-document.ts';
import { notifyApp } from '@/app/model/app-notifications.ts';
import { libraryJournal } from './library-journal.ts';

export const useRuleProfilesStore = defineStore('rule-profiles', () => {
  const client = useControlClient();
  const automation = useAutomationStore();
  const profiles = useRuleProfiles(client, () => automation.persistent);
  const library = libraryJournal(client);
  const memory = computed(() => automation.persistent === false);
  const loading = computed(() => memory.value ? profiles.loading.value : library.snapshot.value === null);
  const packs = computed(() => memory.value ? profiles.packs.value : library.snapshot.value?.catalog.packs ?? []);
  const activeId = computed(() => memory.value ? profiles.activeId.value : library.snapshot.value?.catalog.activeId ?? 'default');
  const context = () => library.snapshot.value;

  function universe() {
    return {
      eventIds: automation.behavior.events.map((event) => event.id),
      actionIds: automation.behavior.actions.map((action) => action.id),
    };
  }

  async function guarded(work: () => Promise<void>): Promise<void> {
    profiles.setError(null);
    try {
      await work();
    } catch (failure) {
      if (!(failure instanceof ControlCallError && failure.code === 'cancelled')) profiles.setError(errorMessage(failure));
      throw failure;
    }
  }

  const applyProfile = (profile: RuleProfile, applied: AppliedRuleTemplate[]): Promise<void> =>
    guarded(async () => {
      if (!memory.value) await library.request({ operation: 'import-profile', profile: { id: profile.id, name: profile.name, description: profile.description }, entries: applied }, context());
      else { await automation.createProfileRecords(applied); await profiles.registerPack(profile, applied); }
      await automation.refresh();
    });

  const switchProfile = (id: string): Promise<void> =>
    guarded(async () => {
      if (!memory.value) await library.request({ operation: 'switch-profile', id }, context());
      else await profiles.switchProfile(id, universe());
      await automation.refresh();
    });

  const createProfile = (name: string): Promise<void> =>
    guarded(async () => {
      if (memory.value) await profiles.createPack(name);
      else {
        const base = slugProfileId(name);
        if (!base) throw new Error('profile names need a letter or digit');
        let id = base; let counter = 2;
        while (packs.value.some((pack) => pack.id === id)) { const suffix = `-${counter++}`; id = `${base.slice(0, 64 - suffix.length)}${suffix}`; }
        await library.request({ operation: 'create-profile', id, name: name.trim().slice(0, 80), description: '' }, context());
      }
    });

  const deleteProfile = (id: string): Promise<void> =>
    guarded(async () => {
      if (!memory.value) await library.request({ operation: 'delete-profile', id }, context());
      else await profiles.deletePack(id);
      await automation.refresh();
    });

  const renameProfile = (id: string, name: string): Promise<void> =>
    guarded(async () => {
      const trimmed = name.trim().slice(0, 80);
      if (!trimmed) throw new Error('profile names need a letter or digit');
      if (memory.value) await profiles.renamePack(id, trimmed);
      else await library.request({ operation: 'rename-profile', id, name: trimmed }, context());
    });

  // Duplication is the host-local form of export+import: the same document
  // pipeline rebuilds the records under fresh ids, so an empty-action event
  // is skipped exactly as it would be when importing the exported file.
  async function duplicateProfile(id: string): Promise<void> {
    const ids = universe();
    const pack = resolvedPacks(packs.value, ids.eventIds, ids.actionIds).find((entry) => entry.id === id);
    if (!pack) {
      profiles.setError(`unknown profile ${id}`);
      return;
    }
    const exported = buildProfileDoc(pack, automation.behavior.events, automation.behavior.actions);
    const sourceName = pack.id === DEFAULT_PROFILE_ID || pack.name === ''
      ? i18n.global.t('automations.profile.default')
      : pack.name;
    const copyName = i18n.global.t('automations.profile.copyName', { name: sourceName }).slice(0, 80);
    const base = Array.from(`${pack.id}-copy`).slice(0, 64).join('');
    let copyId = base;
    let counter = 2;
    while (packs.value.some((entry) => entry.id === copyId)) {
      const suffix = `-${counter++}`;
      copyId = `${Array.from(base).slice(0, 64 - suffix.length).join('')}${suffix}`;
    }
    if (exported.entries === 0) {
      await createProfile(copyName);
      if (exported.skipped > 0) {
        notifyApp({
          message: i18n.global.t('automations.profile.duplicateSkipped', { count: exported.skipped }, exported.skipped),
          tone: 'warning',
        });
      }
      return;
    }
    exported.doc.id = copyId;
    exported.doc.name = copyName;
    const parsed = parseRuleProfileImport(JSON.stringify(exported.doc));
    if (!parsed.profile) {
      profiles.setError(`duplicate failed: ${parsed.errors.join('; ')}`);
      return;
    }
    const applied = instantiateProfile(parsed.profile);
    await applyProfile(parsed.profile, applied);
    if (exported.skipped > 0) {
      notifyApp({
        message: i18n.global.t('automations.profile.duplicateSkipped', { count: exported.skipped }, exported.skipped),
        tone: 'warning',
      });
    }
  }

  async function exportProfile(id: string): Promise<void> {
    profiles.setNotice(null);
    const ids = universe();
    const pack = resolvedPacks(packs.value, ids.eventIds, ids.actionIds).find((entry) => entry.id === id);
    if (!pack) {
      profiles.setError(`unknown profile ${id}`);
      return;
    }
    const exported = buildProfileDoc(pack, automation.behavior.events, automation.behavior.actions);
    try {
      const result = await client.call<{ ok: boolean; path: string }>('system.saveFile', {
        filename: `${pack.id}.tikprofile.json`,
        content: `${JSON.stringify(exported.doc, null, 2)}\n`,
      });
      const path = result.path;
      notifyApp({
        message: i18n.global.t('automations.profileExported', { path }),
        tone: 'ok',
        actions: [
          {
            id: 'copy',
            label: i18n.global.t('common.copy'),
            run: () => { void navigator.clipboard.writeText(path); },
          },
          {
            id: 'open-folder',
            label: i18n.global.t('common.openFolder'),
            run: () => { void client.call('system.revealFile', { path }).catch(() => {}); },
          },
        ],
      });
    } catch (failure) {
      profiles.setError(`export failed: ${errorMessage(failure)}`);
    }
  }

  async function saveOwned(kind: 'action' | 'event', record: LiveAction | LiveEvent, base: AutomationWriteBase): Promise<AutomationRecordVersion> {
    const profile = activeId.value;
    if (!memory.value) {
      const current = library.snapshot.value;
      if (!current) throw new ControlCallError('capability_unavailable', 'Read the current library before saving into a profile.');
      if (!base.host || base.host.hostId !== current.hostId || base.host.hostInstanceId !== current.hostInstanceId) {
        throw new ControlCallError('host_restarted', 'The Owner host changed. Read and review the current record.');
      }
      const version = current.resourceVersions.find((entry) => entry.scope === kind && entry.id === record.id)?.revision;
      if ((base.create && version !== undefined) || (!base.create && version !== base.revision)) {
        throw new ControlCallError('revision_conflict', 'The saved record changed. Read and review it before saving.');
      }
      const membership = kind === 'action' ? 'actionIds' : 'eventIds';
      const existingOwner = current.catalog.packs.find((pack) => pack[membership].includes(record.id))?.id ?? 'default';
      // Creation needs an explicit owner; updating an existing record preserves
      // its owner. Transfer is a separate reviewed assign-record mutation.
      const owner = base.create ? profile : existingOwner;
      const submitted = structuredClone(record);
      const completion = await library.submit({ operation: 'save-record', kind, record: submitted, profileId: owner }, current);
      const revision = completion.resourceVersions.find((entry) => entry.scope === kind && entry.id === submitted.id)?.revision;
      if (!revision) throw new ControlCallError('protocol', 'The Owner did not confirm the owned record revision.');
      await automation.refresh();
      return { record: submitted, revision, host: { hostId: current.hostId, hostInstanceId: current.hostInstanceId } };
    }
    const result = await automation.saveRecordAndRefresh(kind, record, base);
    try {
      if (!await profiles.adoptRule(kind, record.id, profile)) profiles.setError(i18n.global.t('definitionRecovery.profileFailed', { reason: profiles.error.value ?? '' }));
    }
    catch (failure) { profiles.setError(i18n.global.t('definitionRecovery.profileFailed', { reason: errorMessage(failure) })); }
    return result;
  }

  const saveAction = (action: LiveAction, base: AutomationWriteBase): Promise<AutomationRecordVersion> => saveOwned('action', action, base);
  const saveEvent = (event: LiveEvent, base: AutomationWriteBase): Promise<AutomationRecordVersion> => saveOwned('event', event, base);

  async function deleteOwned(kind: AutomationKind, id: string, revision: AutomationRevision, host?: AutomationHost | null): Promise<void> {
    if (!memory.value) {
      const current = library.snapshot.value;
      if (!current) throw new ControlCallError('capability_unavailable', 'Read the current library before deleting an owned record.');
      if (!host || host.hostId !== current.hostId || host.hostInstanceId !== current.hostInstanceId) {
        throw new ControlCallError('host_restarted', 'The Owner host changed. Read and review the current record.');
      }
      const version = current.resourceVersions.find((entry) => entry.scope === kind && entry.id === id)?.revision;
      if (!version || revision !== version) {
        throw new ControlCallError('revision_conflict', 'The saved record changed. Read and review it before deleting.');
      }
      await library.submit({ operation: 'delete-record', kind, id }, current);
      await automation.refresh();
      return;
    }
    await automation.deleteRecord(kind, id, revision, host);
  }

  const deleteRecord = (kind: AutomationKind, id: string, revision: AutomationRevision, host?: AutomationHost | null): Promise<void> =>
    deleteOwned(kind, id, revision, host);
  const deleteAction = (id: string, revision: AutomationRevision, host?: AutomationHost | null): Promise<void> =>
    deleteOwned('action', id, revision, host);
  const deleteEvent = (id: string, revision: AutomationRevision, host?: AutomationHost | null): Promise<void> =>
    deleteOwned('event', id, revision, host);

  return {
    packs,
    activeId,
    loading,
    error: profiles.error,
    notice: profiles.notice,
    loadProfiles: async () => {
      // Startup loads profiles alongside discovery. Do not select the persistent
      // Owner journal before the host's persistence capability has been read.
      let memoryHost = memory.value;
      if (automation.persistent === null) {
        const info = await client.call<{ features?: { persistence?: boolean } }>('system.info', {}).catch(() => null);
        memoryHost = info?.features?.persistence === false;
        if (memoryHost) await automation.refresh();
      }
      if (memoryHost) await profiles.loadProfiles();
      else { profiles.setError(null); try { await library.refreshSnapshot(); await library.refresh(); } catch (failure) { profiles.setError(errorMessage(failure)); } }
    },
    applyProfile,
    switchProfile,
    createProfile,
    deleteProfile,
    renameProfile,
    duplicateProfile,
    exportProfile,
    saveAction,
    saveEvent,
    deleteRecord,
    deleteAction,
    deleteEvent,
  };
});
