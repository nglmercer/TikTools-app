import { expect, test, type Page } from '@playwright/test';
import { join } from 'node:path';
import { writeWidgetFixtures } from '../tests/widget-fixtures.ts';

import {
  makeTestChatEnvelope,
  makeTestFollowEnvelope,
  makeTestGiftCombo,
  makeTestGiftEnvelope,
  makeTestShareEnvelope,
  makeTestSubscribeEnvelope,
} from '../shared/test-events.ts';
import { gatewayAvailable, readStagedSettings, startGateway, type RunningGateway } from './gateway-harness.ts';

test.skip(!gatewayAvailable, 'needs the plugins-example-tiktools checkout (set TIKTOOLS_PLUGINS_REPO)');

let gateway: RunningGateway;

test.beforeAll(async () => {
  gateway = await startGateway();
  await writeWidgetFixtures(join(gateway.widgetsDir, 'cloud-overlay', 'documents'));
});

test.afterAll(async () => {
  await gateway.stop();
});

async function waitForHook(page: Page): Promise<void> {
  await expect
    .poll(() =>
      page.evaluate(
        () => window.__tiktoolsWidgetTest !== undefined,
      ),
    )
    .toBe(true);
}

async function waitForStatus(page: Page, status: string): Promise<void> {
  await waitForHook(page);
  await expect
    .poll(() =>
      page.evaluate(() => {
        const hook = window.__tiktoolsWidgetTest;
        if (!hook) throw new Error('widget test hook is not installed');
        return hook.connectionStatus();
      }),
    )
    .toBe(status);
}

test('gateway serves widget bundles from the staged layout', async ({ request }) => {
  for (const kind of ['follow', 'gift', 'chat', 'share', 'subscribe', 'cloud-overlay']) {
    const response = await request.get(`${gateway.baseUrl}/widgets/${kind}/`);
    expect(response.ok()).toBe(true);
    expect(response.headers()['content-type']).toContain('text/html');
  }
});

test('gateway reads credentials from the per-plugin settings file', async () => {
  const stored = (await readStagedSettings(gateway.dataDir)) as Record<string, unknown>;
  // The harness wrote these tokens; the running gateway must have adopted
  // them (not generated its own from a different file) for auth below.
  expect(stored['token']).toBe(gateway.token);
  expect(stored['widgetToken']).toBe(gateway.widgetToken);
});

test('follow alert arrives over the real widget transport', async ({ page }) => {
  // Served by the gateway itself: connecting back proves the real
  // loopback Origin passes the origin allowlist.
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-follow`);
  await waitForStatus(page, 'connected');
  // The fragment is stripped after boot: no credential rides in the URL.
  expect(page.url()).not.toContain('token=');
  expect(page.url()).not.toContain('#');
  gateway.sendEvent(makeTestFollowEnvelope());
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText('Viewer Name')).toBeVisible();
  await expect(card).toBeHidden({ timeout: 8000 });
});

test('share alert arrives over the real widget transport', async ({ page }) => {
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-share`);
  await waitForStatus(page, 'connected');
  gateway.sendEvent(makeTestShareEnvelope({ user: { nickname: 'live-sharer' } }));
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText('live-sharer')).toBeVisible();
  await expect(card.getByText('shared the LIVE!')).toBeVisible();
});

test('subscribe alert arrives over the real widget transport', async ({ page }) => {
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-subscribe`);
  await waitForStatus(page, 'connected');
  gateway.sendEvent(makeTestSubscribeEnvelope({ user: { nickname: 'live-subscriber' } }));
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText('live-subscriber')).toBeVisible();
  await expect(card.getByText('just subscribed!')).toBeVisible();
});

test('chat messages arrive over the real widget transport', async ({ page }) => {
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-chat`);
  await waitForStatus(page, 'connected');
  gateway.sendEvent(makeTestChatEnvelope({ comment: 'transport hello' }));
  await expect(page.locator('.fixture-card').getByText('transport hello')).toBeVisible();
  await expect(page.locator('.fixture-card')).toHaveCount(1);
});

test('gift combo aggregates over the real widget transport', async ({ page }) => {
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-gift`);
  await waitForStatus(page, 'connected');
  for (const envelope of makeTestGiftCombo(3, { giftName: 'Rose', diamondCount: 1 })) {
    gateway.sendEvent(envelope);
  }
  const card = page.locator('.fixture-card');
  await expect(card).toBeVisible();
  await expect(card.getByText('Rose')).toBeVisible();
  await expect(card.getByText('×3')).toBeVisible();
  await expect(card).toBeHidden({ timeout: 8000 });
});

test('scripted document runs in the gateway page and hears the bridge', async ({ page }) => {
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-scripted`);
  await waitForStatus(page, 'connected');
  gateway.sendEvent(makeTestFollowEnvelope());
  const card = page.locator('.fixture-card');
  await expect(card.getByText('bonus 2')).toBeVisible();
  gateway.sendEvent(makeTestGiftEnvelope());
  await expect(card.getByText('bonus 3')).toBeVisible();
});

test('cross-origin pages cannot subscribe to the widget stream', async ({ page }) => {
  // A foreign page tries the widget stream directly. Browsers always send
  // the real Origin and page scripts cannot forge it, so the gateway must
  // refuse the handshake before granting any topic — no credential needed
  // anywhere for the same-origin path to stay safe.
  const socketUrl = `${gateway.baseUrl.replace(/^http/, 'ws')}/ws/widgets?doc=fixture-follow`;
  await page.route('http://127.0.0.1:9/**', async (route) => {
    await route.fulfill({
      contentType: 'text/html',
      body: [
        '<!doctype html><title>pending</title><script>',
        `const socket = new WebSocket(${JSON.stringify(socketUrl)});`,
        "socket.onopen = () => { document.title = 'open'; };",
        "socket.onerror = () => { document.title = 'error'; };",
        '</script>',
      ].join('\n'),
    });
  });
  await page.goto('http://127.0.0.1:9/evil.html');
  await expect
    .poll(() => page.evaluate(() => document.title))
    .toBe('error');
  gateway.sendEvent(makeTestFollowEnvelope());
  await expect(page.locator('.fixture-card')).toHaveCount(0);
});


test('opaque chat and standalone emotes retain metadata through the real gateway', async ({ page }) => {
  await page.route('https://cdn.example.test/**', (route) => route.fulfill({ status: 200, contentType: 'image/png', body: Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aDQAAAABJRU5ErkJggg==', 'base64') }));
  await page.goto(`${gateway.baseUrl}/widgets/cloud-overlay/#doc=fixture-chat`);
  await waitForStatus(page, 'connected');
  const envelope = makeTestChatEnvelope({ comment: 'Hola 👩🏽‍💻 世界', msgId: '9007199254740993' });
  const payload = envelope.data as { event: { data: Record<string, unknown> } };
  payload.event.data.emotes = [{ id: '987654', imageUrl: 'https://cdn.example.test/emote.png', packageId: 'creator' }];
  gateway.sendEvent(envelope);
  await expect(page.locator('.fixture-card')).toContainText('Hola 👩🏽‍💻 世界');
  await expect(page.locator('.fixture-card img.chat-emote')).toHaveCount(1);
  const standalone = structuredClone(envelope);
  const standaloneEvent = (standalone.data as { event: { id: string; type: string; data: Record<string, unknown> } }).event;
  standaloneEvent.id = 'standalone';
  standaloneEvent.type = 'tiktok.emote_chat';
  // A separate canonical type may legitimately use the same upstream id.
  delete standaloneEvent.data.comment;
  gateway.sendEvent(standalone);
  await expect(page.locator('.fixture-card')).toHaveCount(2);
  await expect(page.locator('.fixture-card img.chat-emote')).toHaveCount(2);
});
