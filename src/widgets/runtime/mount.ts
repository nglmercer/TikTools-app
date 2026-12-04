/**
 * Single-bundle boot for the unified overlay runtime. One bundle serves
 * every widget kind path; the boot sequence:
 *
 *   1. Read the document: either the validated base64url `overlay` fragment
 *      param (new style) or compiled from legacy inputs — widget kind from
 *      the URL path, behavior options from the query string, style from the
 *      `design` fragment param — so existing OBS sources keep working.
 *   2. Preview (`#demo=…`) or live mode, exactly as the legacy host.
 */
import { createApp, h } from 'vue';
import OverlayHost from './OverlayHost.vue';
import { compileLegacyDocument } from './compile-legacy.ts';
import { documentV2FromFragment } from './validate.ts';
import { compileCloudV1Document } from './compile-cloud-v1.ts';
import { decodeOverlayFragment } from '../../shared/cloud-overlay-fragment.ts';
import { overlayKinds, type OverlayKind } from './document.ts';
import { designFromHash } from '../sdk/design.ts';
import '../sdk/utility.generated.css';
import '../sdk/standalone.css';

/** Preview when the fragment carries any non-empty `demo` key. The legacy
 * union of accepted values was a quirk — the value never influenced which
 * samples play — so the unified runtime treats presence as the signal,
 * which also fixes ranking/roulette preview (absent from the old union). */
export function isPreviewHash(hash: string): boolean {
  const demo = new URLSearchParams(hash.replace(/^#/, '')).get('demo');
  return demo !== null && demo !== '';
}

export function kindFromPath(pathname: string): OverlayKind {
  // Scan every segment: the gateway serves `/widgets/<kind>/` while the
  // static test server serves `/<kind>/` — the kind is whichever segment
  // names one, independent of the mounting prefix.
  for (const segment of pathname.split('/').filter(Boolean)) {
    if ((overlayKinds as readonly string[]).includes(segment)) return segment as OverlayKind;
  }
  return 'follow';
}

export function boot(): void {
  // Input precedence: native v2 document, then a compiled v1 cloud document
  // (existing cloud-overlay OBS URLs), then the legacy per-kind compilation.
  const document = documentV2FromFragment(window.location.hash)
    ?? compileCloudV1Document(decodeOverlayFragment(window.location.hash))
    ?? compileLegacyDocument(kindFromPath(window.location.pathname), window.location.search, designFromHash(window.location.hash));
  const mode = isPreviewHash(window.location.hash) ? 'preview' : 'live';
  createApp({
    render: () => h(OverlayHost, { document, mode }),
  }).mount('#app');
}
