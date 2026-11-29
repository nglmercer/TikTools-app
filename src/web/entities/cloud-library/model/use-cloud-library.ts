import { useControlClient } from '@/shared/api/use-control-client.ts';
import { isDocument, isPage, type Document, type Kind, type Meta, type Page, type Scope } from '../api/library-wire.ts';

export interface LibraryPageRequest {
  scope: Scope;
  kind: Kind | null;
  /** Already trimmed; empty means no text filter. */
  query: string;
  /** Cursor of the page to fetch, or `null` for the first one. */
  after: string | null;
}

/**
 * Reads the Cloud library through the control API. Replies are untrusted until the wire guards accept them,
 * so a malformed page or a document that does not match the requested revision rejects instead of reaching the UI.
 */
export function useCloudLibrary(): {
  list(request: LibraryPageRequest): Promise<Page>;
  read(scope: Scope, item: Meta): Promise<Document>;
} {
  const client = useControlClient();
  return {
    async list({ scope, kind, query, after }) {
      const result = await client.call<unknown>('cloudLibrary.list', { scope, kind, query: query || null, after });
      if (!isPage(result, scope)) throw new Error('invalid page');
      return result;
    },
    async read(scope, item) {
      const result = await client.call<unknown>('cloudLibrary.read', { scope, id: item.id, revision: item.revision });
      if (!isDocument(result, item)) throw new Error('invalid document');
      return result;
    },
  };
}
