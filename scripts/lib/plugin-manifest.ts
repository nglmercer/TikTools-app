import { readFile } from 'node:fs/promises';
import { assertPluginId } from './plugin-id.ts';

export type ExamplePluginManifest = {
  id?: unknown;
  entry?: unknown;
  runtime?: unknown;
  version?: unknown;
  [key: string]: unknown;
};

export function requiredManifestString(value: unknown, field: string, file: string): string {
  if (typeof value !== 'string' || value.trim().length === 0) {
    throw new Error(`${file} has no valid ${field}`);
  }
  return value;
}

export async function readExamplePluginManifest(manifestPath: string): Promise<{
  manifest: ExamplePluginManifest;
  id: string;
  runtime: string;
}> {
  const manifest = JSON.parse(await readFile(manifestPath, 'utf8')) as ExamplePluginManifest;
  return {
    manifest,
    id: assertPluginId(manifest.id, manifestPath),
    runtime: requiredManifestString(manifest.runtime, 'runtime', manifestPath),
  };
}
