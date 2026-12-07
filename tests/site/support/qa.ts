import { mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import type { Locator, Page } from '@playwright/test';

/** Review screenshots and evidence files are written only when TIKTOOLS_E2E_DEBUG=1, as in playwright.site.config.ts. */
export const qaArtifacts = process.env.TIKTOOLS_E2E_DEBUG === '1';

let artifactRoot: Promise<string> | undefined;

function qaArtifactRoot(): Promise<string> {
  artifactRoot ??= mkdtemp(join(tmpdir(), 'tiktools-site-qa-'));
  return artifactRoot;
}

async function qaArtifactPath(name: string): Promise<string> {
  return join(await qaArtifactRoot(), basename(name));
}

export function qaScreenshot(target: Page, name: string, options?: { fullPage?: boolean }): Promise<void>;
export function qaScreenshot(target: Locator, name: string): Promise<void>;
export async function qaScreenshot(target: Page | Locator, name: string, options: { fullPage?: boolean } = {}): Promise<void> {
  if (!qaArtifacts) return;
  const path = await qaArtifactPath(name);
  // Only Page screenshots accept fullPage, so narrow on a Page-only member.
  if ('goto' in target) await target.screenshot({ path, ...options });
  else await target.screenshot({ path });
}

export async function qaWrite(name: string, content: string): Promise<void> {
  if (!qaArtifacts) return;
  await writeFile(await qaArtifactPath(name), content);
}
