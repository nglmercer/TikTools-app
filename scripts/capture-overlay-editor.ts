import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, type Locator } from '@playwright/test';
import { baseHostState, installFakeHost, openApp } from '../tests/e2e/fixtures/tiktools-host.ts';
import { ROUTE, RPC } from '../tests/shared/index.ts';

const baseURL = process.env.TIKTOOLS_CAPTURE_URL ?? 'http://127.0.0.1:42927';
const output = process.env.TIKTOOLS_CAPTURE_OUT ?? '/tmp/tiktools-overlay-editor';

async function dragBy(locator: Locator, dx: number, dy: number): Promise<void> {
  const box = await locator.boundingBox();
  if (!box) throw new Error('drag target is not visible');
  const x = box.x + box.width / 2;
  const y = box.y + box.height / 2;
  await locator.page().mouse.move(x, y);
  await locator.page().mouse.down();
  await locator.page().mouse.move(x + dx, y + dy, { steps: 8 });
  await locator.page().mouse.up();
}

await mkdir(output, { recursive: true });
const browser = await chromium.launch({
  args: ['--disable-lcd-text', '--font-render-hinting=none'],
});
const context = await browser.newContext({
  baseURL,
  viewport: { width: 1600, height: 950 },
  deviceScaleFactor: 1,
  colorScheme: 'dark',
  reducedMotion: 'reduce',
});
const page = await context.newPage();
const state = baseHostState({ announcedMethods: [RPC.bundlesOverlaysCreate] });
await installFakeHost(page, state, { locale: 'en', theme: 'dark' });
await openApp(page, ROUTE.overlays);
await page.locator('.overlays-page__workspace').waitFor();
await page.screenshot({ path: join(output, '01-local-editor.png') });

const localSeparators = page.locator('.overlays-page__workspace > .editor-workspace__separator');
await dragBy(localSeparators.nth(0), 90, 0);
await dragBy(localSeparators.nth(1), -90, 0);
await page.screenshot({ path: join(output, '02-local-editor-resized.png') });

await page.locator('[data-guide=overlay-cloud-open]').click();
await page.getByRole('button', { name: 'Cloud editor', exact: true }).click();
await page.locator('.cloud-overlays__workspace').waitFor();
await page.getByRole('button', { name: 'Add text', exact: true }).click();
await page.getByRole('button', { name: 'Add avatar', exact: true }).click();
await page.screenshot({ path: join(output, '03-cloud-editor.png') });

const cloudSeparators = page.locator('.cloud-overlays__workspace > .editor-workspace__separator');
await dragBy(cloudSeparators.nth(0), 80, 0);
await dragBy(cloudSeparators.nth(1), -100, 0);
await page.screenshot({ path: join(output, '04-cloud-editor-resized.png') });

await browser.close();
console.log(output);
