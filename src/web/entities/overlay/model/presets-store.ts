import { defineStore } from 'pinia';
import { ref } from 'vue';
import { normalizeDesign } from '../../../../widgets/sdk/design.ts';
import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import { errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { isOverlayKind } from '../lib/overlay-host.ts';

export const PRESETS_STATE_KEY = 'widgets.presets';
export const MAX_PRESETS = 50;
const MAX_NAME = 80;

export interface OverlayPreset {
  id: string;
  name: string;
  kind: OverlayKind;
  design: WidgetStyle;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Bounded read of the stored JSON; malformed entries are dropped, not repaired. */
export function parsePresets(raw: string | null | undefined): OverlayPreset[] {
  if (!raw) return [];
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return [];
  }
  if (!isRecord(parsed) || !Array.isArray(parsed['items'])) return [];
  const presets: OverlayPreset[] = [];
  for (const item of parsed['items']) {
    if (presets.length >= MAX_PRESETS) break;
    if (!isRecord(item)) continue;
    const id = item['id'];
    const name = item['name'];
    const kind = item['kind'];
    if (typeof id !== 'string' || id.length === 0 || id.length > 64) continue;
    if (typeof name !== 'string' || name.trim().length === 0) continue;
    if (!isOverlayKind(kind)) continue;
    presets.push({ id, name: name.slice(0, MAX_NAME), kind, design: normalizeDesign(item['design']) });
  }
  return presets;
}

export const useOverlayPresetsStore = defineStore('overlay-presets', () => {
  const client = useControlClient();
  const items = ref<OverlayPreset[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  async function refresh(): Promise<void> {
    loading.value = true;
    error.value = null;
    try {
      const result = await client.call<{ state: Record<string, string> }>('app.state.get', { keys: [PRESETS_STATE_KEY] });
      items.value = parsePresets(result.state[PRESETS_STATE_KEY]);
    } catch (failure) {
      error.value = errorMessage(failure);
    } finally {
      loading.value = false;
    }
  }

  async function persist(next: OverlayPreset[]): Promise<void> {
    await client.call('app.state.set', { key: PRESETS_STATE_KEY, value: JSON.stringify({ items: next }) });
    items.value = next;
  }

  async function save(name: string, kind: OverlayKind, design: WidgetStyle): Promise<void> {
    const trimmed = name.trim().slice(0, MAX_NAME);
    if (!trimmed) return;
    const id = `preset-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    const next = [{ id, name: trimmed, kind, design: normalizeDesign(design) }, ...items.value].slice(0, MAX_PRESETS);
    try {
      await persist(next);
    } catch (failure) {
      error.value = errorMessage(failure);
    }
  }

  async function remove(id: string): Promise<void> {
    try {
      await persist(items.value.filter((item) => item.id !== id));
    } catch (failure) {
      error.value = errorMessage(failure);
    }
  }

  function get(id: string): OverlayPreset | undefined {
    return items.value.find((item) => item.id === id);
  }

  return { items, loading, error, refresh, save, remove, get };
});
