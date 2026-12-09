import { expect, test, type Page } from '@playwright/test';

declare global {
  interface Window {
    __resizeReports?: number[];
  }
}
import { resolve } from 'node:path';
import { writeWidgetFixtures } from './widget-fixtures.ts';

const documentsDir = resolve(import.meta.dirname, '..', '..', '..', 'dist', 'widgets', 'overlay', 'documents');

test.beforeAll(async () => {
  await writeWidgetFixtures(documentsDir);
});

async function waitForTestHook(page: Page): Promise<void> {
  await expect
    .poll(() =>
      page.evaluate(
        () => window.__tiktoolsWidgetTest !== undefined,
      ),
    )
    .toBe(true);
}

test('widget document keeps a transparent OBS stage', async ({ page }) => {
  await page.goto('/overlay/#doc=fixture-follow');
  await waitForTestHook(page);
  const backgrounds = await page.evaluate(() => {
    const names: string[] = [];
    for (const element of [document.documentElement, document.body]) {
      names.push(getComputedStyle(element).backgroundColor);
    }
    return names;
  });
  expect(backgrounds).toEqual(['rgba(0, 0, 0, 0)', 'rgba(0, 0, 0, 0)']);
  await expect(page.locator('.fixture-card')).toHaveCount(0);
});

test('follow alert from a document appears with the viewer name, then disappears', async ({ page }) => {
  await page.goto('/overlay/#doc=fixture-follow');
  await waitForTestHook(page);
  await page.evaluate(() => {
    const hook = window.__tiktoolsWidgetTest;
    if (!hook) throw new Error('widget test hook is not installed');
    hook.emitTestFollow();
  });
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText('Viewer Name')).toBeVisible();
  await expect(card).toBeHidden({ timeout: 5000 });
});

test('gift combo aggregates into the document template', async ({ page }) => {
  await page.goto('/overlay/#doc=fixture-gift');
  await waitForTestHook(page);
  await page.evaluate(() => {
    const hook = window.__tiktoolsWidgetTest;
    if (!hook) throw new Error('widget test hook is not installed');
    hook.emitTestGiftCombo(3, { giftName: 'Rose' });
  });
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText(/Rose/)).toBeVisible();
  await expect(card.getByText('×3')).toBeVisible();
});

test('chat document renders one card per message', async ({ page }) => {
  await page.goto('/overlay/#doc=fixture-chat');
  await waitForTestHook(page);
  await page.evaluate(() => {
    const hook = window.__tiktoolsWidgetTest;
    if (!hook) throw new Error('widget test hook is not installed');
    hook.emitTestChat({ comment: 'first message' });
    hook.emitTestChat({ comment: 'second message' });
  });
  await expect(page.locator('.fixture-card')).toHaveCount(2);
  await expect(page.getByText('second message')).toBeVisible();
});

test('reports its rendered height to the embedding parent', async ({ page }) => {
  await page.addInitScript(() => {
    window.__resizeReports = [];
    window.addEventListener('message', (event: MessageEvent) => {
      const data: unknown = event.data;
      if (typeof data === 'object' && data !== null && Reflect.get(data, 'type') === 'tiktools:widget-resize') {
        const height: unknown = Reflect.get(data, 'height');
        if (typeof height === 'number') window.__resizeReports?.push(height);
      }
    });
  });
  await page.goto('/overlay/#doc=fixture-ranking&demo=1');
  await expect(page.locator('.fixture-card')).toBeVisible();
  // The first report can precede the samples; wait for a full height.
  await expect
    .poll(() => page.evaluate(() => Math.max(0, ...(window.__resizeReports ?? []))))
    .toBeGreaterThan(50);
});

test('ranking document renders sample rows in preview mode', async ({ page }) => {
  await page.goto('/overlay/#doc=fixture-ranking&demo=1');
  await expect(page.locator('.fixture-card')).toBeVisible();
  await expect(page.getByText('Ana')).toBeVisible();
  await expect(page.getByText('125')).toBeVisible();
});
