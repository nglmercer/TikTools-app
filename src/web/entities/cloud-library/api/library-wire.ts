/**
 * Wire shapes of the cloud library replies and the guards that check them.
 * The host response is untrusted until a guard accepts it, so every field,
 * bound and the exact key set are verified before the UI reads anything.
 */
import { isPlainRecord as record } from '@/shared/api/control-wire.ts';

export type Scope = 'public' | 'mine';
export type Kind = 'template' | 'profile';
export type Status = 'draft' | 'pending' | 'published' | 'rejected' | 'withdrawn';
export interface Meta { id: string; kind: Kind; slug: string; revision: string; title: string; sha256: string; status: Status }
export interface Page { items: Meta[]; nextCursor: string | null }
export interface Document { meta: Meta; document: unknown }

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const decimal = /^[1-9][0-9]*$/;
const digest = /^[0-9a-f]{64}$/;
const kinds = new Set(['template', 'profile']);
const statuses = new Set(['draft', 'pending', 'published', 'rejected', 'withdrawn']);
function isMeta(value: unknown): value is Meta {
  if (!record(value) || Object.keys(value).sort().join(',') !== 'id,kind,revision,sha256,slug,status,title') return false;
  return typeof value.id === 'string' && UUID.test(value.id)
    && typeof value.kind === 'string' && kinds.has(value.kind)
    && typeof value.slug === 'string' && value.slug.length > 0 && value.slug.length <= 256
    && typeof value.title === 'string' && value.title.length > 0 && value.title.length <= 1024
    && typeof value.revision === 'string' && decimal.test(value.revision) && value.revision.length <= 19
    && (value.revision.length < 19 || value.revision <= '9223372036854775807')
    && typeof value.sha256 === 'string' && digest.test(value.sha256)
    && typeof value.status === 'string' && statuses.has(value.status);
}
export function isPage(value: unknown, scope: Scope): value is Page {
  if (!record(value) || Object.keys(value).sort().join(',') !== 'items,nextCursor'
    || !Array.isArray(value.items) || value.items.length > 50
    || !value.items.every((item) => isMeta(item) && (scope !== 'public' || item.status === 'published'))
    || !(value.nextCursor === null || (typeof value.nextCursor === 'string' && UUID.test(value.nextCursor)))) return false;
  return new Set(value.items.map((item: Meta) => item.id)).size === value.items.length;
}
export function isDocument(value: unknown, expected: Meta): value is Document {
  if (!record(value) || Object.keys(value).sort().join(',') !== 'document,meta' || !isMeta(value.meta)) return false;
  return value.meta.id === expected.id && value.meta.revision === expected.revision
    && value.meta.sha256 === expected.sha256 && value.meta.kind === expected.kind
    && value.meta.status === expected.status && value.meta.title === expected.title
    && value.meta.slug === expected.slug && record(value.document);
}

