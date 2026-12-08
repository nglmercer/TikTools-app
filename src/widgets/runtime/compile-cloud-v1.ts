/**
 * Cloud overlay v1 → v2 document compiler.
 *
 * OBS sources copied while cloud overlays spoke schema v1 embed a base64url
 * v1 document in the `overlay` fragment param. Compiling them here keeps
 * those URLs rendering: v1 semantics (static always-on canvas, sticky live
 * fields) map onto the v2 static behavior and canvas layout losslessly.
 */

import type { OverlayDocumentV2, OverlayElement, OverlayKind } from './document.ts';
import { OVERLAY_DOCUMENT_VERSION, overlayKinds } from './document.ts';
import { readOverlayDocumentV2 } from './validate.ts';
import { compileLegacyDocument } from './compile-legacy.ts';
import { normalizeDesign } from '../sdk/design.ts';
import { readElementStyle } from '../../shared/element-style.ts';

/** v1 live field → v2 interpolation token template. */
const FIELD_TEMPLATES: Record<string, string> = {
  'viewer.name': '{{name}}',
  'viewer.handle': '{{username}}',
  'gift.name': '{{gift}}',
  'gift.count': '{{count}}',
  'gift.diamonds': '{{diamonds}}',
  'chat.message': '{{message}}',
  'points.total': '{{points}}',
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function integer(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value);
}

function isOverlayKind(value: unknown): value is OverlayKind {
  return typeof value === 'string' && (overlayKinds as readonly string[]).includes(value);
}

function compileElement(value: unknown): OverlayElement | null {
  if (!isRecord(value) || typeof value.id !== 'string') return null;
  if (!integer(value.x) || !integer(value.y) || !integer(value.width) || !integer(value.height)) return null;
  const style = readElementStyle(value.style);
  if (style === null) return null;
  const box = {
    x: value.x,
    y: value.y,
    width: value.width,
    height: value.height,
    ...(typeof value.opacity === 'number' ? { opacity: value.opacity } : {}),
    ...(Object.keys(style).length > 0 ? { style } : {}),
  };
  const id = value.id;
  if (value.type === 'text') {
    const source = value.source;
    let text = '';
    if (isRecord(source) && source.kind === 'static' && typeof source.text === 'string') {
      text = source.text;
    } else if (isRecord(source) && source.kind === 'field' && typeof source.field === 'string') {
      text = FIELD_TEMPLATES[source.field] ?? '';
    }
    return { id, type: 'text', text, box };
  }
  if (value.type === 'avatar') {
    return { id, type: 'avatar', box };
  }
  if (value.type === 'art') {
    const assetId = typeof value.assetId === 'string' ? value.assetId : '';
    return { id, type: 'art', source: assetId ? { assetId } : 'gift', box };
  }
  if (value.type === 'widget') {
    const widget = value.widget;
    if (!isRecord(widget) || !isRecord(widget.design)) return null;
    if (!isOverlayKind(widget.kind)) return null;
    const kind = widget.kind;
    const design = normalizeDesign(widget.design);
    return { id, type: 'widget', document: compileLegacyDocument(kind, '', design), design, box };
  }
  return null;
}

/**
 * Compiles one untrusted v1 cloud overlay document. Fails closed like the
 * legacy reader: anything structurally off yields null, never a partial.
 */
export function compileCloudV1Document(value: unknown): OverlayDocumentV2 | null {
  if (!isRecord(value) || !isRecord(value.canvas) || !Array.isArray(value.elements)) return null;
  const width = integer(value.canvas.width) ? value.canvas.width : null;
  const height = integer(value.canvas.height) ? value.canvas.height : null;
  if (width === null || height === null) return null;
  const elements: OverlayElement[] = [];
  for (const item of value.elements) {
    const element = compileElement(item);
    if (!element) return null;
    elements.push(element);
  }
  const kind: OverlayKind = isOverlayKind(value.kind) ? value.kind : 'follow';
  // Validate the compiled output through the same gate as native v2 input.
  return readOverlayDocumentV2({
    version: OVERLAY_DOCUMENT_VERSION,
    kind,
    behavior: { type: 'static' },
    layout: { mode: 'canvas', width, height },
    elements,
    style: {},
  });
}
