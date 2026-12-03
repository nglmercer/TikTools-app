/**
 * Editor schema per widget kind — pure data replacing the legacy template
 * registry for the in-app design editor. The editor keeps editing the
 * portable WidgetStyle contract; these schemas declare which fields, layers,
 * tokens and inspector sections each kind offers. Values mirror exactly what
 * sdk/templates.ts used to declare.
 */

import type { WidgetEditorSection, WidgetStyle, WidgetTemplateSchema, WidgetTemplateToken } from '../sdk/template.ts';
import { coreTextFields, textDefaults, type TextField } from '../sdk/text.ts';
import type { OverlayKind } from './document.ts';
import { kindPresets } from './presets.ts';

function templateSchema(
  kind: OverlayKind,
  defaultDesign: WidgetStyle,
  tokens: readonly WidgetTemplateToken[],
): WidgetTemplateSchema {
  const fields = Object.keys(textDefaults[kind]) as TextField[];
  const editorSections: WidgetEditorSection[] = [
    { id: 'layers', groups: [{ controls: ['layers'] }] },
    { id: 'card', groups: [
      { title: 'appearance', controls: ['background', 'accent', 'radius', 'borderColor', 'borderWidth', 'shadow', 'opacity'] },
      { title: 'layout', controls: ['align', 'autoWidth', 'width', 'padding', 'gap'] },
      { title: 'motion', controls: ['motionPreset', 'motionEnterMs', 'motionExitMs', 'motionEasing', 'motionStaggerMs'] },
    ] },
  ];
  return {
    defaultLayers: [
      ...(kind === 'gift' ? [{ id: 'art', kind: 'art' as const }] : []),
      { id: 'avatar', kind: 'avatar' as const },
      ...fields.map((field) => ({ id: `field:${field}`, kind: 'text' as const, field })),
    ],
    textFields: fields,
    requiredTextFields: coreTextFields[kind],
    tokens,
    editorSections,
    defaultDesign,
  };
}

const tokensByKind: Record<OverlayKind, readonly WidgetTemplateToken[]> = {
  follow: ['name', 'username'],
  share: ['name', 'username'],
  subscribe: ['name', 'username'],
  gift: ['name', 'gift', 'count', 'diamonds'],
  chat: ['name', 'username', 'message'],
  likes: ['name', 'username', 'count'],
  ranking: ['name', 'count'],
};

const schemas = new Map<OverlayKind, WidgetTemplateSchema>();

/** The editor schema for one kind — same object identity across calls. */
export function editorSchemaFor(kind: OverlayKind): WidgetTemplateSchema {
  const cached = schemas.get(kind);
  if (cached) return cached;
  const base = templateSchema(kind, kindPresets[kind].style, tokensByKind[kind]);
  const schema = kind === 'ranking'
    ? {
        // Rankings render a title and rows, not alert layers: offer only the
        // title text and card controls the ranking widget actually applies.
        ...base,
        defaultLayers: [{ id: 'field:title', kind: 'text' as const, field: 'title' as const }],
        textFields: ['title' as const],
        requiredTextFields: [],
        editorSections: [
          { id: 'text', groups: [
            { title: 'fields', controls: ['textFields'] },
            { title: 'textAppearance', controls: ['textColor'] },
          ] } satisfies WidgetEditorSection,
          ...base.editorSections.filter((section) => section.id === 'card'),
        ],
      }
    : base;
  schemas.set(kind, schema);
  return schema;
}
