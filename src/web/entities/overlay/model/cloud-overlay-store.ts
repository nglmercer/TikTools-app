import { defineStore } from 'pinia';
import { computed, ref, shallowRef } from 'vue';
import { errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { createOverlay, readOverlay, reviseOverlay } from '../api/cloud-overlays-api.ts';
import { encodeOverlayPayload } from '../../../../shared/cloud-overlay-fragment.ts';
import {
  addElement,
  emptyOverlay,
  removeElement,
  toWire,
  updateElement,
  validateOverlay,
  type OverlayDocument,
  type OverlayElement,
  type OverlayKind,
} from '../../../../shared/cloud-overlay-schema.ts';
import { EditorHistory } from '../lib/editor-history.ts';
import type { ElementStyle } from '../../../../shared/element-style.ts';

const INPUT_COALESCE_MS = 800;

function cloneDocument(document: OverlayDocument): OverlayDocument {
  return JSON.parse(JSON.stringify(document));
}

/**
 * One overlay being edited. The draft lives in memory until saved. A save is refused
 * while the schema reports problems; a saved overlay is revised with the revision the
 * editor last read, so a concurrent change is reported, not overwritten.
 *
 * The same bounded undo/redo history the local widget editor uses is kept here, so
 * every mutation (canvas, metadata, element geometry and content, layer order) can be
 * reverted before it reaches the Cloud.
 */
export const useCloudOverlayStore = defineStore('overlay', () => {
  const client = useControlClient();
  const draft = ref<OverlayDocument>(emptyOverlay('gift', 'New overlay'));
  const overlayId = ref<string | null>(null);
  const revision = ref<number | null>(null);
  const saving = ref(false);
  const error = ref<string | null>(null);
  const copied = ref(false);
  const selectionIds = ref<string[]>([]);
  const selectionId = computed<string | null>(() => selectionIds.value.at(-1) ?? null);
  const history = shallowRef(new EditorHistory<OverlayDocument>());
  const historyRevision = ref(0);
  const savedDocument = shallowRef<OverlayDocument>(cloneDocument(draft.value));
  let lastKey = '';
  let lastAt = 0;
  const problems = computed(() => validateOverlay(draft.value));
  const dirty = computed(() => JSON.stringify(draft.value) !== JSON.stringify(savedDocument.value));
  const canUndo = computed(() => (void historyRevision.value, history.value.canUndo));
  const canRedo = computed(() => (void historyRevision.value, history.value.canRedo));
  const selected = computed<OverlayElement | null>(
    () => draft.value.elements.find((element) => element.id === selectionId.value) ?? null,
  );
  const selectedElements = computed<OverlayElement[]>(
    () => draft.value.elements.filter((element) => selectionIds.value.includes(element.id)),
  );

  function resetHistory(document: OverlayDocument): void {
    savedDocument.value = cloneDocument(document);
    history.value = new EditorHistory<OverlayDocument>();
    historyRevision.value += 1;
    lastKey = '';
    lastAt = 0;
  }

  function startNew(kind: OverlayKind, title: string): void {
    draft.value = emptyOverlay(kind, title);
    overlayId.value = null;
    revision.value = null;
    selectionIds.value = [];
    error.value = null;
    copied.value = false;
    resetHistory(draft.value);
  }

  async function load(id: string): Promise<boolean> {
    try {
      const record = await readOverlay(client, id);
      draft.value = record.document;
      overlayId.value = record.id;
      revision.value = record.revision;
      selectionIds.value = record.document.elements[0] ? [record.document.elements[0].id] : [];
      error.value = null;
      copied.value = false;
      resetHistory(record.document);
      return true;
    } catch (failure) {
      error.value = errorMessage(failure);
      return false;
    }
  }

  async function save(): Promise<boolean> {
    if (problems.value.length > 0 || saving.value) return false;
    saving.value = true;
    error.value = null;
    try {
      const document = toWire(draft.value) as OverlayDocument;
      const written = overlayId.value && revision.value !== null
        ? await reviseOverlay(client, overlayId.value, document, revision.value)
        : await createOverlay(client, document);
      overlayId.value = written.id;
      revision.value = written.revision;
      savedDocument.value = cloneDocument(draft.value);
      return true;
    } catch (failure) {
      error.value = errorMessage(failure);
      return false;
    } finally {
      saving.value = false;
    }
  }

  /** Drops every unsaved change, returning to the last loaded or saved document. */
  function discard(): void {
    draft.value = cloneDocument(savedDocument.value);
    const available = new Set(draft.value.elements.map((element) => element.id));
    const kept = selectionIds.value.filter((id) => available.has(id));
    selectionIds.value = kept.length > 0
      ? kept
      : draft.value.elements[0] ? [draft.value.elements[0].id] : [];
    error.value = null;
    history.value = new EditorHistory<OverlayDocument>();
    historyRevision.value += 1;
    lastKey = '';
    lastAt = 0;
  }

  function restore(next: OverlayDocument | null): void {
    if (!next) return;
    draft.value = next;
    const available = new Set(draft.value.elements.map((element) => element.id));
    const kept = selectionIds.value.filter((id) => available.has(id));
    selectionIds.value = kept.length > 0
      ? kept
      : draft.value.elements[0] ? [draft.value.elements[0].id] : [];
    historyRevision.value += 1;
    lastKey = '';
  }

  function undo(): void {
    restore(history.value.undo(cloneDocument(draft.value)));
  }

  function redo(): void {
    restore(history.value.redo(cloneDocument(draft.value)));
  }

  /** Records the state before a mutation; rapid edits of the same key coalesce. */
  function change(key: string, mutate: () => void, coalesceMs = 0): void {
    const before = cloneDocument(draft.value);
    mutate();
    const now = Date.now();
    if (!(coalesceMs > 0 && key === lastKey && now - lastAt < coalesceMs)) history.value.commit(before);
    lastKey = key;
    lastAt = now;
    historyRevision.value += 1;
  }

  /**
   * Copies the OBS Browser Source URL of the draft. The host stores the document next to
   * the served widget and the URL carries only its reference, so the 6k URL bound no
   * longer limits an overlay; a host that cannot write the file falls back to the
   * embedded fragment and refuses one that does not fit.
   */
  async function copyObsUrl(): Promise<boolean> {
    copied.value = false;
    if (problems.value.length > 0) return false;
    const payload = encodeOverlayPayload(toWire(draft.value));
    if (payload === null) {
      error.value = 'too-large';
      return false;
    }
    const reference = `${overlayId.value ?? 'draft'}-r${revision.value ?? 0}`;
    try {
      await client.call('widgets.copyCloudOverlayUrl', { overlay: payload, id: reference });
      copied.value = true;
      error.value = null;
      return true;
    } catch (failure) {
      error.value = errorMessage(failure);
      return false;
    }
  }

  function selectMany(ids: string[]): void {
    selectionIds.value = [...new Set(ids)];
  }

  function select(id: string | null, additive = false): void {
    if (!id) {
      selectionIds.value = [];
      return;
    }
    if (!additive) {
      selectionIds.value = [id];
      return;
    }
    selectionIds.value = selectionIds.value.includes(id)
      ? selectionIds.value.filter((item) => item !== id)
      : [...selectionIds.value, id];
  }

  function setCanvas(width: number, height: number): void {
    change('canvas', () => {
      draft.value = { ...draft.value, canvas: { width, height } };
    }, INPUT_COALESCE_MS);
  }

  function setTitle(title: string): void {
    change('title', () => {
      draft.value = { ...draft.value, title };
    }, INPUT_COALESCE_MS);
  }

  function setKind(kind: OverlayKind): void {
    change('kind', () => {
      draft.value = { ...draft.value, kind };
    });
  }

  function add(type: OverlayElement['type']): void {
    change(`add:${type}`, () => {
      draft.value = addElement(draft.value, type);
      const added = draft.value.elements.at(-1)?.id;
      selectionIds.value = added ? [added] : [];
    });
  }

  function patch(id: string, update: Partial<Pick<OverlayElement, 'x' | 'y' | 'width' | 'height' | 'opacity'>>): void {
    change(`patch:${id}:${Object.keys(update).join(',')}`, () => {
      draft.value = updateElement(draft.value, id, update);
    }, INPUT_COALESCE_MS);
  }

  function remove(id: string): void {
    change(`remove:${id}`, () => {
      draft.value = removeElement(draft.value, id);
      selectionIds.value = selectionIds.value.filter((item) => item !== id);
      if (selectionIds.value.length === 0 && draft.value.elements[0]) {
        selectionIds.value = [draft.value.elements[0].id];
      }
    });
  }

  function replaceElement(id: string, next: OverlayElement): void {
    change(`element:${id}:${next.type}`, () => {
      draft.value = { ...draft.value, elements: draft.value.elements.map((element) => (element.id === id ? next : element)) };
    }, INPUT_COALESCE_MS);
  }

  function move(id: string, direction: -1 | 1): void {
    const index = draft.value.elements.findIndex((element) => element.id === id);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= draft.value.elements.length) return;
    change(`move:${id}`, () => {
      const elements = [...draft.value.elements];
      const current = elements[index];
      const displaced = elements[target];
      if (!current || !displaced) return;
      elements[index] = displaced;
      elements[target] = current;
      draft.value = { ...draft.value, elements };
    });
  }

  function patchStyle(id: string, update: Partial<ElementStyle>): void {
    const target = draft.value.elements.find((element) => element.id === id);
    if (!target) return;
    const merged: ElementStyle = { ...target.style, ...update };
    for (const key of Object.keys(merged)) {
      if (Reflect.get(merged, key) === undefined) Reflect.deleteProperty(merged, key);
    }
    const hasStyle = Object.keys(merged).length > 0;
    change(`style:${id}:${Object.keys(update).join(',')}`, () => {
      draft.value = {
        ...draft.value,
        elements: draft.value.elements.map((element) =>
          element.id === id ? { ...element, style: hasStyle ? merged : undefined } : element),
      };
    }, INPUT_COALESCE_MS);
  }

  function patchMany(
    updates: Record<string, Partial<Pick<OverlayElement, 'x' | 'y' | 'width' | 'height' | 'opacity'>>>,
  ): void {
    const entries = Object.entries(updates);
    if (entries.length === 0) return;
    change(`patch-many:${entries.map(([id]) => id).join(',')}`, () => {
      let document = draft.value;
      for (const [id, update] of entries) document = updateElement(document, id, update);
      draft.value = document;
    });
  }

  type AlignKind = 'left' | 'center-x' | 'right' | 'top' | 'middle' | 'bottom';

  function referenceBounds(): { x: number; y: number; width: number; height: number } {
    const targets = selectedElements.value;
    if (targets.length <= 1) return { x: 0, y: 0, ...draft.value.canvas };
    const minX = Math.min(...targets.map((element) => element.x));
    const minY = Math.min(...targets.map((element) => element.y));
    const maxX = Math.max(...targets.map((element) => element.x + element.width));
    const maxY = Math.max(...targets.map((element) => element.y + element.height));
    return { x: minX, y: minY, width: maxX - minX, height: maxY - minY };
  }

  function align(kind: AlignKind): void {
    const ids = new Set(selectionIds.value);
    if (ids.size === 0) return;
    const bounds = referenceBounds();
    change(`align:${kind}`, () => {
      draft.value = {
        ...draft.value,
        elements: draft.value.elements.map((element) => {
          if (!ids.has(element.id)) return element;
          switch (kind) {
            case 'left': return { ...element, x: bounds.x };
            case 'center-x': return { ...element, x: Math.round(bounds.x + (bounds.width - element.width) / 2) };
            case 'right': return { ...element, x: bounds.x + bounds.width - element.width };
            case 'top': return { ...element, y: bounds.y };
            case 'middle': return { ...element, y: Math.round(bounds.y + (bounds.height - element.height) / 2) };
            case 'bottom': return { ...element, y: bounds.y + bounds.height - element.height };
          }
        }),
      };
    });
  }

  /** Equal gaps between the outermost selected elements on one axis. */
  function distribute(axis: 'x' | 'y'): void {
    const ids = new Set(selectionIds.value);
    const targets = draft.value.elements.filter((element) => ids.has(element.id));
    if (targets.length < 3) return;
    const sorted = [...targets].sort((left, right) => axis === 'x' ? left.x - right.x : left.y - right.y);
    const first = sorted[0];
    const last = sorted[sorted.length - 1];
    if (!first || !last) return;
    const start = axis === 'x' ? first.x : first.y;
    const end = axis === 'x' ? last.x + last.width : last.y + last.height;
    const total = sorted.reduce((sum, element) => sum + (axis === 'x' ? element.width : element.height), 0);
    const gap = (end - start - total) / (sorted.length - 1);
    const positions = new Map<string, number>();
    let cursor = start;
    for (const element of sorted) {
      positions.set(element.id, Math.round(cursor));
      cursor += (axis === 'x' ? element.width : element.height) + gap;
    }
    change(`distribute:${axis}`, () => {
      draft.value = {
        ...draft.value,
        elements: draft.value.elements.map((element) => {
          const position = positions.get(element.id);
          if (position === undefined) return element;
          return axis === 'x' ? { ...element, x: position } : { ...element, y: position };
        }),
      };
    });
  }

  function moveTo(id: string, targetIndex: number): void {
    const index = draft.value.elements.findIndex((element) => element.id === id);
    if (index < 0 || targetIndex < 0 || targetIndex >= draft.value.elements.length) return;
    change(`move-to:${id}:${targetIndex}`, () => {
      const elements = [...draft.value.elements];
      const [element] = elements.splice(index, 1);
      if (!element) return;
      elements.splice(targetIndex, 0, element);
      draft.value = { ...draft.value, elements };
    });
  }

  function reorder(id: string, to: 'front' | 'back'): void {
    const index = draft.value.elements.findIndex((element) => element.id === id);
    if (index < 0) return;
    change(`reorder:${id}:${to}`, () => {
      const elements = [...draft.value.elements];
      const [element] = elements.splice(index, 1);
      if (!element) return;
      if (to === 'front') elements.push(element);
      else elements.unshift(element);
      draft.value = { ...draft.value, elements };
    });
  }

  return {
    draft,
    overlayId,
    revision,
    saving,
    error,
    copied,
    problems,
    dirty,
    canUndo,
    canRedo,
    selected,
    selectedElements,
    selectionId,
    selectionIds,
    copyObsUrl,
    startNew,
    load,
    save,
    discard,
    undo,
    redo,
    select,
    selectMany,
    setCanvas,
    setTitle,
    setKind,
    add,
    patch,
    remove,
    replaceElement,
    patchStyle,
    patchMany,
    align,
    distribute,
    reorder,
    move,
    moveTo,
  };
});
