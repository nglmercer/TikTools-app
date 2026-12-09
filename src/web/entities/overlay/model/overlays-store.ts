import { defineStore } from 'pinia';
import { ref, shallowRef } from 'vue';
import { errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { isPlainRecord } from '@/shared/api/control-wire.ts';
import { parseGatewayStatus, type GatewayStatus, type WidgetKind } from '../lib/overlay-host.ts';

export const STARTING_RETRIES = 5;
export const STARTING_RETRY_MS = 2_000;

export interface WidgetDiagnostic {
  message: string;
  line?: number;
  column?: number;
}

export interface WidgetDocumentSummary {
  id: string;
  title: string;
  behaviorType: string;
  /** True when the saved template carries a `<script setup>` block. */
  hasScript: boolean;
  updatedAt: number;
}

/**
 * UI-side script detection for badges and guards. The host validator is
 * authoritative; this only mirrors its opt-in marker so the editor can
 * react live while typing.
 */
export function templateHasScript(template: string): boolean {
  return /<script[\s>]/.test(template);
}

export interface WidgetDocument {
  id: string;
  title: string;
  behavior: Record<string, unknown>;
  template: string;
  /** Compiled utility CSS from the last successful save, for the preview. */
  css: string;
  updatedAt: number;
}

function parseSummary(value: unknown): WidgetDocumentSummary | null {
  if (!isPlainRecord(value)) return null;
  const { id, title, behaviorType, hasScript, updatedAt } = value;
  if (typeof id !== 'string' || typeof title !== 'string' || typeof behaviorType !== 'string') return null;
  return {
    id,
    title,
    behaviorType,
    hasScript: hasScript === true,
    updatedAt: typeof updatedAt === 'number' ? updatedAt : 0,
  };
}

function parseDocument(value: unknown): WidgetDocument | null {
  if (!isPlainRecord(value)) return null;
  const { id, title, behavior, template, css, updatedAt } = value;
  if (typeof id !== 'string' || typeof title !== 'string' || typeof template !== 'string' || !isPlainRecord(behavior)) return null;
  return { id, title, behavior: { ...behavior }, template, css: typeof css === 'string' ? css : '', updatedAt: typeof updatedAt === 'number' ? updatedAt : 0 };
}

function parseDiagnostics(value: unknown): WidgetDiagnostic[] {
  if (!Array.isArray(value)) return [];
  const diagnostics: WidgetDiagnostic[] = [];
  for (const entry of value) {
    if (!isPlainRecord(entry) || typeof entry.message !== 'string') continue;
    diagnostics.push({
      message: entry.message,
      line: typeof entry.line === 'number' ? entry.line : undefined,
      column: typeof entry.column === 'number' ? entry.column : undefined,
    });
  }
  return diagnostics;
}

/**
 * Local widget documents. Everything is local-first: documents live in the
 * host (`widgets.documents*` RPCs), the template compiles on save, and the
 * cloud is only a backup store for the sources (later step).
 */
export const useOverlaysStore = defineStore('overlays', () => {
  const client = useControlClient();
  const status = shallowRef<GatewayStatus | null>(null);
  const statusError = ref<string | null>(null);
  const refreshing = ref(false);
  const documents = shallowRef<WidgetDocumentSummary[]>([]);
  const documentsError = ref<string | null>(null);
  const current = shallowRef<WidgetDocument | null>(null);
  const diagnostics = ref<WidgetDiagnostic[]>([]);
  const saving = ref(false);
  const saveError = ref<string | null>(null);
  /** Bumped after every successful save so the preview iframe reloads. */
  const savedTick = ref(0);
  let startingAttempts = 0;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;

  function clearRetry(): void {
    if (retryTimer !== null) clearTimeout(retryTimer);
    retryTimer = null;
  }

  async function probe(): Promise<void> {
    clearRetry();
    refreshing.value = true;
    try {
      status.value = parseGatewayStatus(await client.call<unknown>('widgets.status', {}));
      statusError.value = null;
    } catch (failure) {
      statusError.value = errorMessage(failure);
    } finally {
      refreshing.value = false;
    }
    if (status.value?.state === 'starting' && startingAttempts < STARTING_RETRIES) {
      startingAttempts += 1;
      retryTimer = setTimeout(() => void probe(), STARTING_RETRY_MS);
    }
  }

  function refresh(): Promise<void> {
    startingAttempts = 0;
    return probe();
  }

  async function loadDocuments(): Promise<void> {
    try {
      const result = await client.call<unknown>('widgets.documentsList', {});
      documents.value = Array.isArray(result) ? result.map(parseSummary).filter((doc) => doc !== null) : [];
      documentsError.value = null;
    } catch (failure) {
      documentsError.value = errorMessage(failure);
    }
  }

  async function openDocument(id: string): Promise<boolean> {
    try {
      const loaded = parseDocument(await client.call<unknown>('widgets.documentsGet', { id }));
      if (!loaded) return false;
      current.value = loaded;
      diagnostics.value = [];
      saveError.value = null;
      return true;
    } catch (failure) {
      documentsError.value = errorMessage(failure);
      return false;
    }
  }

  async function createDocument(kind: WidgetKind): Promise<boolean> {
    try {
      const created = parseDocument(await client.call<unknown>('widgets.documentsCreate', { kind }));
      if (!created) return false;
      await loadDocuments();
      current.value = created;
      diagnostics.value = [];
      saveError.value = null;
      return true;
    } catch (failure) {
      documentsError.value = errorMessage(failure);
      return false;
    }
  }

  async function saveCurrent(): Promise<boolean> {
    const draft = current.value;
    if (!draft || saving.value) return false;
    saving.value = true;
    saveError.value = null;
    try {
      const result = await client.call<unknown>('widgets.documentsSave', {
        id: draft.id,
        title: draft.title,
        behavior: draft.behavior,
        template: draft.template,
      });
      if (!isPlainRecord(result)) return false;
      diagnostics.value = parseDiagnostics(result.diagnostics);
      const summary: WidgetDocumentSummary = {
        id: draft.id,
        title: draft.title,
        behaviorType: String(draft.behavior.type ?? ''),
        hasScript: templateHasScript(draft.template),
        updatedAt: typeof result.updatedAt === 'number' ? result.updatedAt : draft.updatedAt,
      };
      documents.value = documents.value.map((doc) => (doc.id === draft.id ? summary : doc));
      const savedCss = typeof result.css === 'string' ? result.css : '';
      current.value = { ...draft, css: savedCss, updatedAt: summary.updatedAt };
      savedTick.value += 1;
      return true;
    } catch (failure) {
      saveError.value = errorMessage(failure);
      return false;
    } finally {
      saving.value = false;
    }
  }

  /** Duplicates the current document as a new local document. */
  async function duplicateCurrent(): Promise<boolean> {
    const draft = current.value;
    if (!draft) return false;
    try {
      const result = await client.call<unknown>('widgets.documentsSave', {
        title: `${draft.title} copy`,
        behavior: draft.behavior,
        template: draft.template,
      });
      if (!isPlainRecord(result) || typeof result.id !== 'string') return false;
      await loadDocuments();
      return await openDocument(result.id);
    } catch (failure) {
      documentsError.value = errorMessage(failure);
      return false;
    }
  }

  /**
   * Deletes any document by id (list context menu). Deleting a
   * background document leaves the open editor untouched; deleting
   * the open one adopts the first remaining document.
   */
  async function deleteDocumentById(id: string): Promise<boolean> {
    try {
      await client.call('widgets.documentsDelete', { id });
      const wasCurrent = current.value?.id === id;
      if (wasCurrent) {
        current.value = null;
        diagnostics.value = [];
      }
      await loadDocuments();
      if (wasCurrent) {
        const next = documents.value[0];
        if (next) await openDocument(next.id);
      }
      return true;
    } catch (failure) {
      documentsError.value = errorMessage(failure);
      return false;
    }
  }

  async function deleteCurrent(): Promise<boolean> {
    const draft = current.value;
    return draft ? deleteDocumentById(draft.id) : false;
  }

  /** Duplicates any document by id without switching the editor to it. */
  async function duplicateDocumentById(id: string): Promise<boolean> {
    try {
      const loaded = parseDocument(await client.call<unknown>('widgets.documentsGet', { id }));
      if (!loaded) return false;
      const result = await client.call<unknown>('widgets.documentsSave', {
        title: `${loaded.title} copy`,
        behavior: loaded.behavior,
        template: loaded.template,
      });
      if (!isPlainRecord(result) || typeof result.id !== 'string') return false;
      await loadDocuments();
      return true;
    } catch (failure) {
      documentsError.value = errorMessage(failure);
      return false;
    }
  }

  /**
   * Publishes a backup copy of the current document to the cloud. The cloud
   * stores the source (title, behavior, template) as a new revisioned row;
   * it never edits or executes it. Scripted documents back up too: the
   * server re-validates them with the shared compiler (allowlisted imports
   * only) and labels them `hasScript`. Restoring happens from the cloud
   * library, where a scripted backup is flagged before it is applied.
   */
  async function publishBackup(): Promise<{ ok: boolean; message: string }> {
    const draft = current.value;
    if (!draft) return { ok: false, message: '' };
    try {
      const result = await client.call<{ id?: unknown; revision?: unknown }>('bundles.overlays.create', {
        document: { title: draft.title, behavior: draft.behavior, template: draft.template },
      });
      const ok = typeof result?.id === 'string' && typeof result?.revision === 'number';
      return { ok, message: ok ? '' : 'invalid backup response' };
    } catch (failure) {
      return { ok: false, message: errorMessage(failure) };
    }
  }

  async function copyDocumentUrlById(id: string): Promise<{ ok: boolean; message: string }> {
    try {
      const result = await client.call<{ ok?: unknown }>('widgets.copyDocumentUrl', { id });
      return { ok: result?.ok === true, message: '' };
    } catch (failure) {
      return { ok: false, message: errorMessage(failure) };
    }
  }

  async function copyCurrentUrl(): Promise<{ ok: boolean; message: string }> {
    const draft = current.value;
    if (!draft) return { ok: false, message: '' };
    return copyDocumentUrlById(draft.id);
  }

  return {
    status,
    statusError,
    refreshing,
    documents,
    documentsError,
    current,
    diagnostics,
    saving,
    saveError,
    savedTick,
    refresh,
    loadDocuments,
    openDocument,
    createDocument,
    saveCurrent,
    deleteCurrent,
    deleteDocumentById,
    duplicateCurrent,
    duplicateDocumentById,
    publishBackup,
    copyCurrentUrl,
    copyDocumentUrlById,
    dispose: clearRetry,
  };
});
