/**
 * An in-memory automation host for store and journal tests: it serves the behavior snapshot with per-record
 * revisions, applies create/update/delete and enablement changes, and keeps the app-state sidecar that the
 * rule profiles use. Pass `handle` to `createFakeControlClient` (or wrap it with `nativeDefinitionHost`); a test that
 * needs one call to behave differently answers that call first and delegates the rest.
 */
import type { BehaviorSnapshot, LiveAction, LiveEvent } from '../../../src/automation/behavior/types.ts';
import { ControlCallError, type ControlCallOptions, type ResourceVersion, type RpcParams } from '@/shared/api/control-client.ts';
import { ERROR_CODE, RPC, defined } from '../../shared/index.ts';
import { isLiveAction, isLiveEvent } from './automation.ts';
import { isRecord } from './json.ts';

type AutomationRecord = LiveAction | LiveEvent;

/** One entry of an `automation.set_enablement` call. */
export interface EnablementChange {
  kind: 'action' | 'event';
  id: string;
  enabled: boolean;
}

const isEnablementChange = (value: unknown): value is EnablementChange =>
  isRecord(value) && (value['kind'] === 'action' || value['kind'] === 'event') && typeof value['id'] === 'string' && typeof value['enabled'] === 'boolean';

/** The record a create/update call carries, checked against the shape of its kind. */
function submittedRecord(kind: 'action' | 'event', value: unknown): AutomationRecord | undefined {
  if (value === undefined) return undefined;
  if (kind === 'action' && isLiveAction(value)) return value;
  if (kind === 'event' && isLiveEvent(value)) return value;
  throw new Error(`expected a ${kind} record, got ${JSON.stringify(value)}`);
}

const emptySnapshot = (): BehaviorSnapshot => ({ actions: [], events: [], plugins: [], actionTypes: [], translations: {} });

export interface AutomationHostSeed {
  /** The records the host starts with; each gets revision "1" unless `revisions` says otherwise. */
  source?: Partial<BehaviorSnapshot>;
  /** The app-state sidecar served by `app.state.get` and written by `app.state.set`. */
  appState?: Record<string, string>;
  /** Whether `system.info` reports persistence (profiles then go through the library journal). Defaults to true. */
  persistence?: boolean;
}

export function createAutomationHost(seed: AutomationHostSeed = {}) {
  const source: BehaviorSnapshot = { ...emptySnapshot(), ...seed.source };
  const appState: Record<string, string> = seed.appState ?? {};
  const revisions = new Map<string, string>();
  for (const record of source.actions) revisions.set(`action:${record.id}`, '1');
  for (const record of source.events) revisions.set(`event:${record.id}`, '1');
  /** Methods that changed something, in call order. */
  const writes: string[] = [];
  /** Every enablement change received, in order, including ones for records the host no longer has. */
  const enablements: EnablementChange[] = [];

  const versionsOf = (): ResourceVersion[] => [
    ...source.actions.map((record) => ({ kind: 'automation', scope: 'action', id: record.id, revision: defined(revisions.get(`action:${record.id}`)) })),
    ...source.events.map((record) => ({ kind: 'automation', scope: 'event', id: record.id, revision: defined(revisions.get(`event:${record.id}`)) })),
  ];
  const bump = (key: string): string => {
    const revision = String(BigInt(revisions.get(key) ?? '0') + 1n);
    revisions.set(key, revision);
    return revision;
  };
  const recordsOf = (kind: 'action' | 'event'): AutomationRecord[] => (kind === 'action' ? source.actions : source.events);

  function setEnablement(params: RpcParams | undefined) {
    const updates = params?.updates;
    if (!Array.isArray(updates) || !updates.every(isEnablementChange)) throw new Error('expected a list of enablement changes');
    const changes: EnablementChange[] = updates;
    const missing: Array<{
      kind: string;
      id: string;
    }> = [];
    for (const change of changes) {
      enablements.push(change);
      const row = recordsOf(change.kind).find((candidate) => candidate.id === change.id);
      if (!row) {
        missing.push({ kind: change.kind, id: change.id });
        continue;
      }
      row.enabled = change.enabled;
      bump(`${change.kind}:${change.id}`);
    }
    return { updated: changes.length - missing.length, missing };
  }

  function handle(method: string, params?: RpcParams, options?: ControlCallOptions): unknown {
    if (method === RPC.systemInfo) return { features: { persistence: seed.persistence ?? true } };
    if (method === RPC.automationRuns) return { runs: [] };
    if (method === RPC.appStateGet) return { state: { ...appState } };
    if (method === RPC.automationSnapshot) {
      options?.onMetadata?.({ resourceVersions: versionsOf() });
      return structuredClone(source);
    }
    writes.push(method);
    if (method === RPC.appStateSet) {
      const key = params?.key;
      const value = params?.value;
      if (typeof key !== 'string' || typeof value !== 'string') throw new Error('expected an app state key and value');
      appState[key] = value;
      return { ok: true };
    }
    if (method === RPC.automationSetEnablement) return setEnablement(params);
    if (method !== RPC.automationCreate && method !== RPC.automationUpdate && method !== RPC.automationDelete) throw new Error(`unexpected ${method}`);
    const kind = params?.kind;
    if (kind !== 'action' && kind !== 'event') throw new Error(`expected an action or event kind, got ${String(kind)}`);
    const record = submittedRecord(kind, params?.record);
    const id = record?.id ?? params?.id;
    if (typeof id !== 'string') throw new Error('expected a record id');
    const list = recordsOf(kind);
    const index = list.findIndex((row) => row.id === id);
    if (method === RPC.automationCreate && index >= 0) throw new ControlCallError(ERROR_CODE.revisionConflict, 'Already created');
    const cascaded: ResourceVersion[] = [];
    if (method === RPC.automationDelete) {
      if (index >= 0) list.splice(index, 1);
      // Persistent host deletion removes dangling action references from every
      // event in the same write; the fake host exposes the same cascade.
      if (index >= 0 && kind === 'action') {
        for (const event of source.events) {
          if (!event.actionIds.includes(id)) continue;
          event.actionIds = event.actionIds.filter((actionId) => actionId !== id);
          cascaded.push({ kind: 'automation', scope: 'event', id: event.id, revision: bump(`event:${event.id}`) });
        }
      }
    } else if (record) {
      if (index < 0) list.push(structuredClone(record));
      else list[index] = structuredClone(record);
    }
    const revision = bump(`${kind}:${id}`);
    options?.onMetadata?.({ resourceVersions: [{ kind: 'automation', scope: kind, id, revision }, ...cascaded] });
    return method === RPC.automationDelete ? { id, deleted: index >= 0 } : structuredClone(record);
  }

  return { source, appState, revisions, writes, enablements, handle };
}
