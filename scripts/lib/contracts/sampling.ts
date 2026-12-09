/** Representative sample values derived from the automation JSON Schema. */

import { kindForSchema, resolveSchema, type JsonRecord, type Schema } from './schema.ts';

export function sampleForSchema(schema: Schema, root: JsonRecord): unknown {
  const resolved = resolveSchema(schema, root);
  if (typeof resolved === 'boolean') return resolved ? {} : null;
  if (resolved.enum?.length) return resolved.enum[0];
  if (resolved.anyOf || resolved.oneOf) {
    const variants = resolved.anyOf ?? resolved.oneOf ?? [];
    const nonNull = variants.find((variant) => kindForSchema(variant, root) !== 'null');
    return sampleForSchema(nonNull ?? variants[0] ?? true, root);
  }
  switch (Array.isArray(resolved.type) ? resolved.type.find((type) => type !== 'null') : resolved.type) {
    case 'string': return 'sample';
    case 'number':
    case 'integer': return 1;
    case 'boolean': return false;
    case 'array': return [];
    case 'object': {
      const result: JsonRecord = {};
      for (const [key, value] of Object.entries(resolved.properties ?? {})) {
        result[key] = sampleForSchema(value, root);
      }
      return result;
    }
    default: return {};
  }
}

export function sampleForField(name: string, schema: Schema, root: JsonRecord, eventType?: string): unknown {
  switch (name) {
    case 'giftName': return 'Rose';
    case 'giftId': return '5655';
    case 'comment': return 'Hello there';
    case 'msgId': return '1';
    case 'method': return 'WebcastSampleMessage';
    case 'emitType': return 'plugin.sample';
    // A fresh internal emit has no nesting; the generic number sampler (1)
    // would misrepresent it as already-nested.
    case 'depth': return 0;
    // `action` discriminates the social/member trigger: follow is 1, share
    // is 3, and anything else is the generic social/join case. The generic
    // sampler (1 for every number) made share/social/join samples claim to
    // be follows, so filters and previews tested against the wrong shape.
    case 'action': {
      if (eventType === 'tiktok.share') return 3;
      if (eventType === 'tiktok.repost') return 4;
      if (eventType === 'tiktok.follow') return 1;
      if (eventType === 'tiktok.social' || eventType === 'tiktok.join') return 0;
      return sampleForSchema(schema, root);
    }
    default: return sampleForSchema(schema, root);
  }
}
