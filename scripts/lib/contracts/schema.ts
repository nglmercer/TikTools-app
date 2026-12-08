/** JSON Schema helpers shared by the contract generator outputs. */

export type Schema = boolean | SchemaObject;
export type SchemaObject = {
  [key: string]: unknown;
  $ref?: string;
  type?: string | string[];
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  anyOf?: Schema[];
  oneOf?: Schema[];
  allOf?: Schema[];
  additionalProperties?: boolean | Schema;
  enum?: unknown[];
};

export type JsonRecord = Record<string, unknown>;

export function isRecord(value: unknown): value is JsonRecord {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

export function schemaObject(value: unknown): SchemaObject {
  return isRecord(value) ? value as SchemaObject : {};
}

function refName(ref: string): string {
  return ref.split('/').pop() ?? ref;
}

export function resolveSchema(schema: Schema, root: JsonRecord): Schema {
  if (typeof schema !== 'object' || !schema.$ref) return schema;
  const defs = root.$defs;
  if (!isRecord(defs)) return schema;
  return schemaObject(defs[refName(schema.$ref)]);
}

export function typeNameFromSchema(schema: Schema, root: JsonRecord): string {
  const resolved = resolveSchema(schema, root);
  if (typeof resolved === 'boolean') return resolved ? 'JsonValue' : 'never';
  if (resolved.$ref) return refName(resolved.$ref);
  if (resolved.enum?.length) {
    return resolved.enum.map((value) => JSON.stringify(value)).join(' | ');
  }
  if (resolved.anyOf || resolved.oneOf) {
    const variants = resolved.anyOf ?? resolved.oneOf ?? [];
    return variants.map((variant) => typeNameFromSchema(variant, root)).join(' | ') || 'JsonValue';
  }
  if (resolved.allOf?.length) {
    return resolved.allOf.map((variant) => typeNameFromSchema(variant, root)).join(' & ');
  }
  if (Array.isArray(resolved.type)) {
    return resolved.type.map((type) => typeNameFromSchema({ type }, root)).join(' | ');
  }
  switch (resolved.type) {
    case 'string': return 'string';
    case 'number':
    case 'integer': return 'number';
    case 'boolean': return 'boolean';
    case 'null': return 'null';
    case 'array': return `${resolved.items ? typeNameFromSchema(resolved.items, root) : 'JsonValue'}[]`;
    case 'object': {
      if (!resolved.properties) return 'JsonObject';
      const fields = Object.entries(resolved.properties).map(([key, value]) => `${JSON.stringify(key)}: ${typeNameFromSchema(value, root)}`);
      return `{ ${fields.join('; ')} }`;
    }
    default: return 'JsonValue';
  }
}

/** Scalar family used by the editor pickers (operators, input widgets). */
export function kindForSchema(schema: Schema, root: JsonRecord): string {
  const resolved = resolveSchema(schema, root);
  if (typeof resolved === 'boolean') return 'unknown';
  if (resolved.anyOf || resolved.oneOf) {
    const variants = resolved.anyOf ?? resolved.oneOf ?? [];
    const nonNull = variants.find((variant) => typeNameFromSchema(variant, root) !== 'null');
    return nonNull ? kindForSchema(nonNull, root) : 'null';
  }
  if (Array.isArray(resolved.type)) {
    const nonNull = resolved.type.find((type) => type !== 'null');
    return nonNull ? kindForSchema({ type: nonNull }, root) : 'null';
  }
  switch (resolved.type) {
    case 'integer':
    case 'number': return 'number';
    case 'boolean': return 'boolean';
    case 'array': return 'array';
    case 'object': return 'object';
    case 'null': return 'null';
    case 'string': return 'string';
    default: return 'unknown';
  }
}

function interfaceForDefinition(name: string, schema: SchemaObject, root: JsonRecord): string {
  // Enums and unions have no properties: emit a type alias, never an empty interface.
  if (!schema.properties && (schema.enum?.length || schema.anyOf || schema.oneOf)) {
    return `export type ${name} = ${typeNameFromSchema(schema, root)};\n`;
  }
  const properties = schema.properties ?? {};
  const required = new Set(schema.required ?? []);
  const lines = [`export interface ${name} {`];
  for (const [key, value] of Object.entries(properties)) {
    const optional = required.has(key) ? '' : '?';
    lines.push(`  ${JSON.stringify(key)}${optional}: ${typeNameFromSchema(value, root)};`);
  }
  lines.push('}', '');
  return lines.join('\n');
}

export function generatedTypeSource(schema: JsonRecord): string {
  const defs = isRecord(schema.$defs) ? schema.$defs : {};
  const definitions = Object.entries(defs)
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([name, value]) => interfaceForDefinition(name, schemaObject(value), schema))
    .join('\n');
  return `// THIS FILE IS GENERATED. Run bun scripts/task.ts contracts.\n\nimport type { JsonValue } from './json-value.ts';\n\n${definitions}`;
}

export function generatedJsonValueSource(): string {
  return `// THIS FILE IS GENERATED. Run bun scripts/task.ts contracts.\n\n// Canonical definitions live in src/shared/json.ts so generic layers\n// never import automation for plain JSON types.\nexport type { JsonArray, JsonObject, JsonPrimitive, JsonValue } from '../../../shared/json.ts';\n`;
}

export function generatedIndexSource(names: string[]): string {
  return `// THIS FILE IS GENERATED. Run bun scripts/task.ts contracts.\n\nexport type { JsonArray, JsonObject, JsonPrimitive, JsonValue } from './json-value.ts';\nexport type { ${names.join(', ')} } from './automation-events.ts';\n`;
}
