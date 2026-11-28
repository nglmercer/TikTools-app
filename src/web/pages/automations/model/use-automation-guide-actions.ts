import type { Ref } from 'vue';
import type { LiveAction } from '../../../../automation/behavior/types.ts';
import { guideAction, guideScope } from '@/features/guided-help/model/guide-vocabulary.ts';
import { useGuideActions } from '@/features/guided-help/model/use-guide-actions.ts';
import type { useAutomationControls } from '@/features/manage-automations/model/use-automation-controls.ts';
import type { LibraryArea } from '@/widgets/automation-library/model/library-tab.ts';
import type { useAutomationLibraryData } from './use-automation-library-data.ts';
import type { useAutomationRecordSession } from './use-automation-record-session.ts';

type Session = ReturnType<typeof useAutomationRecordSession>;
type LibraryData = ReturnType<typeof useAutomationLibraryData>;

export interface AutomationGuideContext {
  owner: Readonly<Ref<HTMLElement | null>>;
  editor: Session['editor'];
  editing: Session['editing'];
  closeEditor: Session['closeEditor'];
  newAction: Session['newAction'];
  libraryTab: Session['libraryTab'];
  librarySelected: Session['librarySelected'];
  area: Readonly<Ref<LibraryArea>>;
  selected: Readonly<Ref<string | null>>;
  events: LibraryData['events'];
  actions: LibraryData['actions'];
  availableTypes: LibraryData['availableTypes'];
  snapshot: ReturnType<typeof useAutomationControls>['snapshot'];
}

/**
 * Semantic preparation steps the automations page offers to guided tours.
 *
 * Every step returns true only when it changed state toward the target, so a
 * tour can tell "already there" from "made progress". The shared sequence is
 * always: leave a record that is open, switch to the right area, then select
 * the record.
 */
export function useAutomationGuideActions(context: AutomationGuideContext): void {
  const { editor, editing, closeEditor, newAction, libraryTab, librarySelected, area, selected, events, actions, availableTypes, snapshot } = context;

  function typeAvailable(typeId: string): boolean {
    return availableTypes.value.has(typeId);
  }

  function matchesType(action: LiveAction, typeId: string): boolean {
    return action.typeId === typeId && typeAvailable(typeId);
  }

  function matchesTag(action: LiveAction, tag: string): boolean {
    const type = snapshot.value.actionTypes.find((candidate) => candidate.id === action.typeId);
    if (!type) return false;
    return type.tag === tag && typeAvailable(type.id);
  }

  function typeIdOf(action: string, prefix: string): string {
    return action.startsWith(prefix) ? action.slice(prefix.length) : '';
  }

  /** Closes an open editor, then switches to `target`; true when either happened. */
  function leaveToArea(target: 'events' | 'actions'): boolean {
    if (editing.value) { closeEditor(); return true; }
    if (area.value !== target) { libraryTab.value = target; return true; }
    return false;
  }

  /** Selects `record`, or closes the editor when it is already the selected one. */
  function selectRecord(id: string): boolean {
    if (!editing.value && selected.value === id) { closeEditor(); return true; }
    if (selected.value === id) return false;
    librarySelected.value = id;
    return true;
  }

  function openFirst(kind: 'event' | 'action'): boolean {
    if (editor.dirty.value || editing.value?.kind === kind) return false;
    const target = kind === 'event' ? 'events' : 'actions';
    if (leaveToArea(target)) return true;
    const first = (kind === 'event' ? events : actions).value[0];
    return first ? selectRecord(first.id) : false;
  }

  /**
   * Opens only an existing action that satisfies the specialized guide's type
   * contract. Returning false when none exists is deliberate: the tour must end
   * as unavailable rather than present an unrelated editor as if it were fetch,
   * media or TTS.
   */
  function openMatchingAction(matches: (action: LiveAction) => boolean): boolean {
    if (editor.dirty.value) return false;
    const current = editing.value;
    if (current?.kind === 'action' && matches(current.record)) return false;
    if (leaveToArea('actions')) return true;
    const match = actions.value.find(matches);
    return match ? selectRecord(match.id) : false;
  }

  function createActionType(typeId: string): boolean {
    if (editor.dirty.value || !typeId || !typeAvailable(typeId)) return false;
    const type = snapshot.value.actionTypes.find((candidate) => candidate.id === typeId);
    if (!type) return false;
    if (editing.value?.kind === 'action' && editing.value.record.typeId === typeId) return false;
    if (leaveToArea('actions')) return true;
    newAction(type);
    return true;
  }

  function openOrCreateActionType(typeId: string): boolean {
    if (!typeId || !typeAvailable(typeId)) return false;
    if (actions.value.some((action) => matchesType(action, typeId))) {
      return openMatchingAction((action) => matchesType(action, typeId));
    }
    return createActionType(typeId);
  }

  function revealActionField(target: string, scope: Element | Document): boolean {
    const key = /^\[data-guide="action-field:([^"]+)"\]$/.exec(target)?.[1];
    if (!key) return false;
    const element = [...scope.querySelectorAll('[data-guide^="action-field:"]')]
      .find((candidate) => candidate.getAttribute('data-guide') === `action-field:${key}`);
    const toggle = element?.closest('.base-disclosure')?.querySelector('.base-disclosure__toggle');
    if (!(toggle instanceof HTMLElement) || toggle.getAttribute('aria-expanded') === 'true') return false;
    toggle.click();
    return true;
  }

  function selectArea(next: LibraryArea): boolean {
    if (editor.dirty.value || (!editing.value && area.value === next)) return false;
    libraryTab.value = next;
    return true;
  }

  useGuideActions(guideScope.automations, {
    [guideAction.automation.selectEvents]: () => selectArea('events'),
    [guideAction.automation.selectActions]: () => selectArea('actions'),
    [guideAction.automation.selectVariables]: () => selectArea('variables'),
    [guideAction.automation.openEvent]: () => openFirst('event'),
    [guideAction.automation.openAction]: () => openFirst('action'),
    'automation.openActionType:core.fetch': () => openMatchingAction((action) => matchesType(action, 'core.fetch')),
    'automation.openActionType:audio.play': () => openMatchingAction((action) => matchesType(action, 'audio.play')),
    'automation.openActionTag:tts': () => openMatchingAction((action) => matchesTag(action, 'tts')),
    'automation.openActionType:*': ({ action }) => {
      const typeId = typeIdOf(action, 'automation.openActionType:');
      return typeId ? openMatchingAction((record) => matchesType(record, typeId)) : false;
    },
    'automation.createActionType:*': ({ action }) => createActionType(typeIdOf(action, 'automation.createActionType:')),
    'automation.openOrCreateActionType:*': ({ action }) => openOrCreateActionType(typeIdOf(action, 'automation.openOrCreateActionType:')),
    [guideAction.automation.revealActionField]: ({ target, scope }) => revealActionField(target, scope),
  }, context.owner);
}
