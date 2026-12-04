import { expect, test } from '@playwright/test';

test('likes widget renders backend snapshots without summing events', async ({ page }) => {
  await page.goto('/likes/');
  await expect.poll(() => page.evaluate(() => window.__tiktoolsWidgetTest !== undefined)).toBe(true);
  await page.evaluate(() => {
    const hook = window.__tiktoolsWidgetTest;
    if (!hook) throw new Error('widget test hook is not installed');
    const snapshot = { topic: 'live.likes-ranking-full', data: { creatorId: 'creator', roomId: 'room', integrityStatus: 'degraded', leaders: [{ userId: '1', uniqueId: 'ana', nickname: 'Ana', rank: 1, score: 15 }] } };
    hook.emitEnvelope(snapshot);
    hook.emitEnvelope(snapshot);
  });
  await expect(page.getByText('Ranking incomplete')).toBeVisible();
  await expect(page.locator('.overlay-board-row')).toHaveCount(1);
  await expect(page.locator('.overlay-board-row')).toContainText('Ana');
  await expect(page.locator('.overlay-board-row')).toContainText('15');
  await page.evaluate(() => {
    const hook = window.__tiktoolsWidgetTest;
    if (!hook) throw new Error('widget test hook is not installed');
    hook.emitEnvelope({ topic: 'live.likes-ranking-full', data: { creatorId: 'creator', roomId: 'new-room', leaders: [] } });
  });
  await expect(page.locator('.overlay-board-row')).toHaveCount(0);
  await expect(page.getByText('Ranking incomplete')).toHaveCount(0);
});
