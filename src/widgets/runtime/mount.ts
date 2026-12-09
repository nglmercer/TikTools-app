/**
 * Single-bundle boot for widget documents.
 *
 * The OBS URL fragment carries only `#doc=<id>` — no credential ever
 * enters the page. The host wrote the manifest (`documents/{id}.json`),
 * the compiled component (`{id}.js`) and the compiled stylesheet
 * (`{id}.css`) next to this bundle when the document was saved. Boot
 * fetches the manifest, validates the behavior config, injects the
 * stylesheet and mounts the behavior host, which connects the gateway
 * stream (same-origin pages authenticate by Origin) before importing the
 * component module; its bare `vue` import resolves through the page
 * importmap. Preview mode (`#demo=1`) needs no gateway connection:
 * samples drive the behavior.
 */
import { createApp, h } from 'vue';
import WidgetHost from './WidgetHost.vue';
import type { OverlayBehavior, WidgetManifest } from './document.ts';

const DOC_ID = /^[A-Za-z0-9_-]{1,64}$/;
const ARTIFACT = /^[A-Za-z0-9_-]+\.(?:js|css)$/;

export function isPreviewHash(hash: string): boolean {
  const demo = new URLSearchParams(hash.replace(/^#/, '')).get('demo');
  return demo !== null && demo !== '';
}

function readBehavior(value: unknown): OverlayBehavior | null {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const record = value as Record<string, unknown>;
  const positiveMs = (input: unknown): number | null =>
    typeof input === 'number' && Number.isFinite(input) && input >= 0 && input <= 600_000 ? Math.round(input) : null;
  const intIn = (input: unknown, min: number, max: number): number | null =>
    typeof input === 'number' && Number.isInteger(input) && input >= min && input <= max ? input : null;
  switch (record.type) {
    case 'alert': {
      if (record.event !== 'follow' && record.event !== 'share' && record.event !== 'subscribe') return null;
      const visibleMs = positiveMs(record.visibleMs);
      return visibleMs === null ? null : { type: 'alert', event: record.event, visibleMs };
    }
    case 'gift-combo': {
      const visibleMs = positiveMs(record.visibleMs);
      const comboTimeoutMs = positiveMs(record.comboTimeoutMs);
      const minDiamonds = positiveMs(record.minDiamonds);
      if (visibleMs === null || comboTimeoutMs === null || minDiamonds === null) return null;
      return { type: 'gift-combo', visibleMs, comboTimeoutMs, minDiamonds };
    }
    case 'chat-list': {
      const limit = intIn(record.limit, 1, 500);
      return limit === null ? null : { type: 'chat-list', limit };
    }
    case 'leaderboard': {
      const limit = intIn(record.limit, 1, 500);
      return limit === null ? null : { type: 'leaderboard', limit };
    }
    case 'ranking': {
      if (typeof record.rankingId !== 'string' || !record.rankingId.trim()) return null;
      return { type: 'ranking', rankingId: record.rankingId };
    }
    case 'reveal': {
      if (typeof record.rankingId !== 'string' || !record.rankingId.trim()) return null;
      return {
        type: 'reveal',
        rankingId: record.rankingId,
        ...(typeof record.competitionId === 'string' && record.competitionId ? { competitionId: record.competitionId } : {}),
      };
    }
    default:
      return null;
  }
}

function readManifest(value: unknown, id: string): WidgetManifest | null {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const record = value as Record<string, unknown>;
  if (record.id !== id) return null;
  if (typeof record.js !== 'string' || !ARTIFACT.test(record.js) || !record.js.endsWith('.js')) return null;
  if (typeof record.css !== 'string' || !ARTIFACT.test(record.css) || !record.css.endsWith('.css')) return null;
  const behavior = readBehavior(record.behavior);
  if (!behavior) return null;
  return { id, behavior, js: record.js, css: record.css };
}

function fail(message: string): void {
  const app = document.querySelector('#app');
  if (app) app.textContent = message;
}

export async function boot(): Promise<void> {
  const params = new URLSearchParams(window.location.hash.replace(/^#/, ''));
  const id = params.get('doc') ?? '';
  if (!DOC_ID.test(id)) {
    fail('TikTools widget: missing document id in URL');
    return;
  }
  let manifest: WidgetManifest | null = null;
  try {
    const response = await fetch(`documents/${id}.json`, { cache: 'no-store' });
    if (response.ok) manifest = readManifest(await response.json(), id);
  } catch {
    manifest = null;
  }
  if (!manifest) {
    fail('TikTools widget: document not found. Save the widget in TikTools and copy the URL again.');
    return;
  }

  const link = document.createElement('link');
  link.rel = 'stylesheet';
  link.href = new URL(`documents/${manifest.css}`, window.location.href).href;
  document.head.append(link);

  const componentUrl = new URL(`documents/${manifest.js}`, window.location.href).href;

  const mode = isPreviewHash(window.location.hash) ? 'preview' : 'live';
  createApp({
    render: () => h(WidgetHost, { componentUrl, behavior: manifest.behavior, docId: id, mode }),
  }).mount('#app');
  reportHeightToParent();
}

/**
 * Reports the rendered widget height to the embedding page (the
 * editor's scripted preview iframe) so it can size the frame to the
 * content instead of showing scrollbars. The payload is a number
 * only; receivers must validate origin/source themselves. Top-level
 * OBS loads ignore it (parent is this window).
 */
function reportHeightToParent(): void {
  const host = document.querySelector('.widget-host');
  if (!host || !('ResizeObserver' in window)) return;
  let scheduled = false;
  const report = (): void => {
    if (scheduled) return;
    scheduled = true;
    requestAnimationFrame(() => {
      scheduled = false;
      const height = Math.ceil(host.getBoundingClientRect().height);
      if (height > 0) {
        window.parent.postMessage({ type: 'tiktools:widget-resize', height }, '*');
      }
    });
  };
  new ResizeObserver(report).observe(host);
  report();
}
