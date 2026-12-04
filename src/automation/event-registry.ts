import {
  EVENT_REGISTRY_VERSION as GENERATED_EVENT_REGISTRY_VERSION,
  GENERATED_EVENT_REGISTRY,
} from './contracts/generated/event-registry.generated.ts';
import { isAutocompletePathAvailable } from './autocomplete-registry.ts';
import type { AutomationEvent, JsonObject } from './types.ts';
import type { PluginEventType } from './behavior/types.ts';

/**
 * Runtime loader for the generated event registry
 * (`src/automation/contracts/generated/event-registry.generated.ts`, emitted
 * from the Rust automation schema).
 *
 * This module is UI-agnostic on purpose: `src/automation` never imports from
 * `src/web`. It exposes registry fields (path, TS type, kind, labels, live
 * sample) and sample events. Every autocomplete list, condition field and
 * sample event in the app derives from here — see
 * `web/entities/automation/lib/template-variables.ts` and
 * `automation/behavior/fields.ts`.
 *
 * Field listings hide paths owned by unavailable plugins (see
 * `autocomplete-registry.ts`); samples and `registryHasPath` always read the
 * raw contract.
 */

export type RegistryFieldKind = 'string' | 'number' | 'boolean' | 'object' | 'array' | 'null' | 'unknown';

export interface RegistryField {
  path: string;
  tsType: string;
  kind: RegistryFieldKind;
  optional: boolean;
  options?: Array<{ value: string; label: { en: string; es: string } }>;

  i18key?: string;
  label: { en: string; es: string };
  hint?: { en: string; es: string };
  sample?: unknown;
  sourceField?: string;
  /** Protobuf provenance (`x-native-source`); absent on TikTools-only fields. */
  sourceMethod?: string;
  sourcePath?: string;
  sourceJsonPath?: string;
  sourceProtoType?: string;
  sourceCardinality?: 'optional' | 'required' | 'repeated';
  sourceTransform?: string;
}

export interface RegistrySourceField {
  name: string;
  tsType: string;
  optional: boolean;
}

export interface RegistryEventEntry {
  dataInterface: string;
  sourceInterface: string;
  note?: string;
  sampleEvent: AutomationEvent;
  fields: RegistryField[];
  sourceFields: RegistrySourceField[];
}

interface RegistryFile {
  version: number;
  generatedBy: string;
  generatedFrom: readonly string[];
  events: Record<string, RegistryEventEntry>;
}

// Generated boundary: the Rust emitter owns this literal; the wrapper only reads it.
const REGISTRY = GENERATED_EVENT_REGISTRY as unknown as RegistryFile;

export const EVENT_REGISTRY_VERSION = GENERATED_EVENT_REGISTRY_VERSION;

/**
 * Plugin-declared event types merged from the behavior snapshot (see
 * setPluginEventTypes). Built-in entries stay frozen from JSON; plugin
 * entries live here so conditions, filters, samples, and autocomplete treat
 * both uniformly without touching generated code.
 */
const PLUGIN_OVERLAY = new Map<string, { entry: RegistryEventEntry; meta: PluginEventType }>();

function overlayEntryFor(type: PluginEventType): RegistryEventEntry {
  const pluginId = type.source.kind === 'plugin' ? type.source.pluginId : 'unknown';
  const fields: RegistryField[] = (type.fields ?? [])
    .filter((field) => typeof field.path === 'string' && (field.path.startsWith('event.data.') || field.path.startsWith('event.user.')))
    .map((field) => {
      const leaf = field.path.split('.').pop() ?? field.path;
      const kind: RegistryFieldKind = field.kind === 'number' ? 'number' : field.kind === 'boolean' ? 'boolean' : 'string';
      const options = (field.options ?? [])
        .filter((option) => option && typeof option.value === 'string')
        .map((option) => ({
          value: option.value,
          label: { en: option.label?.default ?? option.value, es: option.label?.default ?? option.value },
        }));
      return {
        path: field.path,
        tsType: kind,
        kind,
        optional: true,
        options: options.length > 0 ? options : undefined,
        i18key: field.label?.i18key,
        label: { en: field.label?.default ?? leaf, es: field.label?.default ?? leaf },
        hint: field.hint ? { en: field.hint.default, es: field.hint.default } : undefined,
      };
    });
  const data = type.sample && typeof type.sample === 'object' && !Array.isArray(type.sample)
    ? type.sample
    : {};
  return {
    dataInterface: 'JsonObject',
    sourceInterface: 'plugin:' + pluginId,
    note: 'Declared by plugin ' + pluginId,
    sampleEvent: {
      id: 'sample-event',
      type: type.type,
      timestamp: Date.now(),
      user: { uniqueId: 'usuario_demo' },
      data,
    } as AutomationEvent,
    fields,
    sourceFields: [],
  };
}

/** Replace the plugin overlay (called on every behavior snapshot). */
export function setPluginEventTypes(types: PluginEventType[]): void {
  PLUGIN_OVERLAY.clear();
  for (const type of types) {
    if (!type || typeof type.type !== 'string' || !type.type) continue;
    PLUGIN_OVERLAY.set(type.type, { entry: overlayEntryFor(type), meta: type });
  }
}

/** Raw plugin declarations currently in the overlay. */
export function pluginEventTypes(): PluginEventType[] {
  return [...PLUGIN_OVERLAY.values()].map((item) => item.meta);
}

/** Every event type the registry knows, in generation order. */

export function registryEventTypes(): string[] {
  return [...Object.keys(REGISTRY.events), ...PLUGIN_OVERLAY.keys()];
}

export function registryEntryFor(eventType: string): RegistryEventEntry | undefined {
  return REGISTRY.events[eventType] ?? PLUGIN_OVERLAY.get(eventType)?.entry;
}

/**
 * All `event.*` paths (with types, labels, samples) for one trigger.
 *
 * Paths owned by an unavailable plugin (see `autocomplete-registry.ts`) are
 * hidden, so the field picker and template autocomplete never recommend
 * enrichment that cannot exist. Pass `includeDisabled` for the raw contract.
 */
export function fieldsForEventType(eventType: string, options?: { includeDisabled?: boolean }): RegistryField[] {
  const fields = registryEntryFor(eventType)?.fields ?? [];
  if (options?.includeDisabled === true) return fields;
  return fields.filter((field) => isAutocompletePathAvailable(field.path, eventType));
}

/** Union of every trigger's fields, deduplicated by path. Gated like above. */
export function allRegistryFields(options?: { includeDisabled?: boolean }): RegistryField[] {
  const includeDisabled = options?.includeDisabled === true;
  const seen = new Set<string>();
  const out: RegistryField[] = [];
  const entries = [
    ...Object.values(REGISTRY.events),
    ...[...PLUGIN_OVERLAY.values()].map(({ entry }) => entry),
  ];
  for (const entry of entries) {
    for (const field of entry.fields) {
      if (seen.has(field.path)) continue;
      if (!includeDisabled && !isAutocompletePathAvailable(field.path)) continue;
      seen.add(field.path);
      out.push(field);
    }
  }
  return out;
}

/** Fresh sample event for a trigger (timestamp refreshed, safe to mutate). */
export function sampleEventForType(eventType: string): AutomationEvent {
  const entry = registryEntryFor(eventType);
  if (!entry) {
    return {
      id: 'sample-event', type: eventType, timestamp: Date.now(),
      user: { uniqueId: 'usuario_demo' }, data: {},
    } as AutomationEvent;
  }
  const clone = structuredClone(entry.sampleEvent);
  clone.timestamp = Date.now();
  return clone;
}

/**
 * Minimal custom-test template for a trigger: the envelope plus the documented
 * data fields with neutral values. No sample user, intel or sentinel metadata
 * (`WebcastSampleMessage`, msgId "1", empty emotes) leaks into a fired event.
 */
export function blankEventForType(eventType: string): AutomationEvent {
  const sample = sampleEventForType(eventType);
  const data = sample.data && typeof sample.data === 'object' && !Array.isArray(sample.data) ? sample.data : {};
  const clean: JsonObject = {};
  for (const [key, value] of Object.entries(data)) {
    if (['method', 'msgId', 'emotes', 'isHistory'].includes(key)) continue;
    if (typeof value === 'string') clean[key] = '';
    else if (Array.isArray(value)) clean[key] = [];
    else if (value && typeof value === 'object') clean[key] = {};
    else clean[key] = value;
  }
  return {
    id: 'custom-event',
    type: eventType,
    timestamp: sample.timestamp,
    data: clean,
  } as AutomationEvent;
}

/**
 * True when the registry documents a path for a trigger (drift guard).
 * Reads the raw contract: availability gating must never make a documented
 * path look undocumented.
 */
export function registryHasPath(eventType: string, path: string): boolean {
  return fieldsForEventType(eventType, { includeDisabled: true }).some((field) => field.path === path);
}
