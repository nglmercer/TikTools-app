import { translator } from '../../src/web/shared/i18n/test-message.ts';
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { assertNoUnhandledCalls, installFakeHost, openApp, readHostState } from './fixtures/tiktools-host.ts';
import { emptyState } from './fixtures/states.ts';
import { RPC } from '../shared/index.ts';

const t = translator();

async function openOverlays(page: Page): Promise<void> {
  await test.step('open the overlays page with the seeded documents', async () => {
    await installFakeHost(page, emptyState(), { theme: 'dark' });
    await openApp(page);
    await page.getByRole('link', { name: t('navigation.overlays'), exact: true }).click();
    await expect(page.getByRole('button', { name: /Gift alert/ })).toBeVisible();
  });
}

test('edits a widget template, saves it, and copies its OBS url', async ({ page }) => {
  await openOverlays(page);

  await test.step('open the gift document template', async () => {
    await page.getByRole('button', { name: /Gift alert/ }).click();
    const template = page.locator('textarea');
    await expect(template).toHaveValue(/sent \{\{ gift \}\}/);
  });

  await test.step('edit the template and save it through the host', async () => {
    await page.locator('textarea').fill('<template><p>Thanks {{ name }}!</p></template>');
    await page.getByRole('button', { name: t('overlays.editor.save'), exact: true }).click();
    await expect(page.getByText(t('overlays.editor.saved'), { exact: true })).toBeVisible();
    const calls = (await readHostState(page)).calls;
    const saved = calls.filter((call) => call.method === RPC.widgetsDocumentsSave);
    expect(saved).toHaveLength(1);
    expect(String(saved[0]?.params.template)).toContain('Thanks {{ name }}!');
  });

  await test.step('switching away and back keeps the saved template', async () => {
    await page.getByRole('button', { name: /Chat message/ }).click();
    await expect(page.locator('textarea')).toHaveValue(/chat-list|: {{ message }}/);
    await page.getByRole('button', { name: /Gift alert/ }).click();
    await expect(page.locator('textarea')).toHaveValue(/Thanks \{\{ name \}\}!/);
  });

  await test.step('copy the OBS url through the host', async () => {
    await page.getByRole('button', { name: t('overlays.source.copy'), exact: true }).click();
    await expect(page.getByRole('button', { name: t('overlays.source.copied'), exact: true })).toBeVisible();
    const calls = (await readHostState(page)).calls;
    expect(calls.some((call) => call.method === RPC.widgetsCopyDocumentUrl)).toBe(true);
  });

  await assertNoUnhandledCalls(page);
});
