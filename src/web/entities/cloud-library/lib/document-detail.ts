import { isPlainRecord } from '@/shared/api/control-wire.ts';
import { localizedText } from '@/shared/i18n/i18n.ts';

/** What the library shows about an open document, read defensively from its portable JSON. */
export interface DocumentDetail {
  title: string;
  description: string;
  /** Name of the event a template creates, or empty. */
  event: string;
  /** Names of the actions a template creates. */
  names: string[];
  /** Titles of the templates a profile bundles. */
  templates: string[];
}

function nameOf(value: unknown): string {
  return isPlainRecord(value) && typeof value.name === 'string' ? value.name : '';
}

function templateTitle(value: unknown): string {
  return isPlainRecord(value) && isPlainRecord(value.template) ? localizedText(value.template.title) : '';
}

/** The fields the library displays; `null` when the document is not an object. Unknown fields are ignored. */
export function describeDocument(document: unknown): DocumentDetail | null {
  if (!isPlainRecord(document)) return null;
  return {
    title: localizedText(document.title) || (typeof document.name === 'string' ? document.name : ''),
    description: localizedText(document.description),
    event: nameOf(document.event),
    names: Array.isArray(document.actions) ? document.actions.map(nameOf).filter(Boolean) : [],
    templates: Array.isArray(document.templates) ? document.templates.map(templateTitle).filter(Boolean) : [],
  };
}
