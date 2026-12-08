import { translator } from '../../src/web/shared/i18n/test-message.ts';

import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { assertNoUnhandledCalls, installFakeHost, openApp, readHostState } from './fixtures/tiktools-host.ts';
import { emptyState } from './fixtures/states.ts';
import { SEL } from './support/selectors.ts';
import { RPC, defined } from '../shared/index.ts';
import { PAUSE_MS } from './support/timeouts.ts';

const t = translator();

declare global {
  interface Window {
    /** Problems the per-frame sampler found; read back once the monitor is stopped. */
    widgetTransitionViolations: string[];
    stopWidgetMonitor: () => void;
  }
}

async function openOverlays(page: Page) {
  const capture = await installFakeHost(page, emptyState(), { theme: 'dark' });
  await openApp(page);
  await page.getByRole('link', { name: t('navigation.overlays'), exact: true }).click();
  // The inspector starts closed; pressing a widget deploys the editor pane.
  await page.locator('.overlays-page__widget-item').first().click();
  await expect(page.getByRole('listbox', { name: t('overlays.editor.sections.layers'), exact: true })).toBeVisible();
  return capture;
}

const layers = (page: Page) => page.getByRole('listbox', { name: t('overlays.editor.sections.layers'), exact: true });

async function backToLayers(page: Page) {
  // A layer detail left open hides the layers list; return to it when shown.
  const back = page.getByRole('button', { name: t('common.back'), exact: true });
  if (await back.isVisible()) {
    await back.click();
  }
}

async function chooseOverlayKind(page: Page, label: string) {
  await page.locator('.overlays-page__widget-item').filter({ hasText: label }).click();
  await backToLayers(page);
}

test('layer text edits update the preview, save, and survive navigation', async ({ page }) => {
  const capture = await openOverlays(page);
  await layers(page).getByRole('option', { name: /Message Text/ }).click();
  const content = page.getByRole('textbox', { name: t('overlays.editor.layerContent'), exact: true });
  await expect(content).toHaveValue('just followed!');
  await content.fill('Thanks {{name}}!');
  await expect(page.locator('.widget-layer-text.is-message')).toHaveText('Thanks Viewer Name!');
  await page.getByRole('button', { name: t('overlays.editor.save'), exact: true }).click();
  await expect(page.getByText(t('overlays.editor.saved'), { exact: true })).toBeVisible();
  expect((await readHostState(page)).calls.some((call) => call.method === RPC.appStateSet && call.params['key'] === 'widgets.design.follow')).toBe(true);
  await page.getByRole('link', { name: t('navigation.feed'), exact: true }).click();
  await page.getByRole('link', { name: t('navigation.overlays'), exact: true }).click();
  await layers(page).getByRole('option', { name: /Message Text/ }).click();
  await expect(content).toHaveValue('Thanks {{name}}!');
  await assertNoUnhandledCalls(page);
  capture.assertClean();
});

test('every widget exposes its default layers in the inspector and preview', async ({ page }) => {
  const capture = await openOverlays(page);
  for (const [kind, fields] of [
    [t('overlays.kinds.follow.name'), [t('overlays.editor.fields.name'), 'Username', 'Message']],
    [t('overlays.kinds.gift.name'), [t('overlays.editor.fields.name'), 'Message', t('overlays.editor.fields.count'), 'Diamonds']],
    [t('overlays.kinds.chat.name'), [t('overlays.editor.fields.name'), 'Message']],
    [t('overlays.kinds.share.name'), [t('overlays.editor.fields.name'), 'Username', 'Message']],
    [t('overlays.kinds.subscribe.name'), [t('overlays.editor.fields.name'), 'Username', 'Message']],
  ] as const) {
    await chooseOverlayKind(page, kind);
    for (const field of fields) {
      await backToLayers(page);
      await layers(page).getByRole('option', { name: new RegExp(field + ' Text') }).click();
      await expect(page.getByRole('textbox', { name: t('overlays.editor.layerContent'), exact: true })).toBeVisible();
    }
    await expect(page.locator(SEL.widgetHost).getByText('Viewer Name', { exact: true }).first()).toBeVisible();
  }
  await assertNoUnhandledCalls(page);
  capture.assertClean();
});

test('gift layers can be removed, undone, and restored with redo', async ({ page }) => {
  const capture = await openOverlays(page);
  await chooseOverlayKind(page, t('overlays.kinds.gift.name'));
  const diamonds = layers(page).getByRole('option', { name: /Diamonds Text/ });
  await diamonds.click();
  await diamonds.hover();
  await diamonds.getByRole('button', { name: t('overlays.editor.layerMenu'), exact: true }).click();
  await page.getByRole('menuitem', { name: t('overlays.editor.removeLayer'), exact: true }).click();
  await expect(layers(page).getByRole('option', { name: /Diamonds Text/ })).toHaveCount(0);
  await expect(page.locator('.widget-layer-text.is-diamonds, .gift-diamonds')).toHaveCount(0);
  await page.getByRole('button', { name: t('overlays.editor.undo'), exact: true }).click();
  await expect(layers(page).getByRole('option', { name: /Diamonds Text/ })).toBeVisible();
  await expect(page.locator('.widget-layer-text.is-diamonds, .gift-diamonds')).toContainText('5,000');
  await page.getByRole('button', { name: t('overlays.editor.redo'), exact: true }).click();
  await expect(page.locator('.widget-layer-text.is-diamonds, .gift-diamonds')).toHaveCount(0);
  await assertNoUnhandledCalls(page);
  capture.assertClean();
});

test('card styles preview, discard, save per widget, and reset', async ({ page }) => {
  const capture = await openOverlays(page);
  await page.getByRole('tab', { name: t('overlays.editor.title'), exact: true }).click();
  const background = page.getByRole('textbox', { name: t('overlays.editor.controls.background'), exact: true });
  await background.fill('#112233');
  await background.press('Enter');
  await expect(page.locator(SEL.followCard)).toHaveCSS('background-color', 'rgb(17, 34, 51)');
  await page.getByRole('button', { name: t('overlays.editor.discard'), exact: true }).click();
  await page.getByRole('dialog').getByRole('button', { name: t('overlays.editor.discardConfirm'), exact: true }).click();
  await expect(page.locator(SEL.followCard)).toHaveCSS('background-color', 'rgb(22, 22, 29)');
  await background.fill('#112233');
  await background.press('Enter');
  await page.getByRole('button', { name: t('overlays.editor.save'), exact: true }).click();
  await expect(page.getByText(t('overlays.editor.saved'), { exact: true })).toBeVisible();
  await chooseOverlayKind(page, t('overlays.kinds.gift.name'));
  await expect(page.locator('.overlay-item-card')).toHaveCSS('background-color', 'rgb(22, 22, 29)');
  await chooseOverlayKind(page, t('overlays.kinds.follow.name'));
  await expect(background).toHaveValue('#112233');
  await page.getByRole('button', { name: t('overlays.editor.options'), exact: true }).click();
  await page.getByRole('menuitem', { name: t('overlays.editor.resetDesign'), exact: true }).click();
  await page.getByRole('button', { name: t('overlays.editor.save'), exact: true }).click();
  await expect(page.locator(SEL.followCard)).toHaveCSS('background-color', 'rgb(22, 22, 29)');
  await assertNoUnhandledCalls(page);
  capture.assertClean();
});

test('rapid replay and tab changes never place alert cards side by side', async ({ page }) => {
  await test.step('open the Overlays page and its Follow preview', async () => {
    await installFakeHost(page, emptyState(), { theme: 'dark' });
    await openApp(page);
    await page.getByRole('link', { name: t('navigation.overlays'), exact: true }).click();
    await expect(page.locator(SEL.followCard)).toBeVisible();
  });
  await test.step('sample every animation frame for overlapping or off-center cards', async () => {
    // Observe every animation frame, including the intermediate transition
    // states that a final visibility assertion would miss.
    await page.evaluate(() => {
      const violations: string[] = [];
      window.widgetTransitionViolations = violations;
      let frame = 0;
      const sample = () => {
        const host = document.querySelector('.widget-host');
        const cards = host?.querySelectorAll('[role="alert"]') ?? [];
        if (cards.length > 1) violations.push('multiple cards');
        const bounds = host?.getBoundingClientRect();
        if (bounds) {
          for (const card of Array.from(cards)) {
            const rect = card.getBoundingClientRect();
            if (Math.abs(rect.x + rect.width / 2 - bounds.x - bounds.width / 2) > 2) {
              violations.push('card moved off center');
            }
          }
        }
        frame = requestAnimationFrame(sample);
      };
      sample();
      window.stopWidgetMonitor = () => cancelAnimationFrame(frame);
    });
  });
  await test.step('replay each preview and switch kinds rapidly', async () => {
    for (const label of [
      t('overlays.kinds.follow.name'),
      'Gift alert',
      t('overlays.kinds.share.name'),
      t('overlays.kinds.subscribe.name'),
      t('overlays.kinds.follow.name'),
    ]) {
      await chooseOverlayKind(page, label);
      await expect(page.locator('.widget-host [role="alert"]')).toBeVisible();
      for (let index = 0; index < 3; index++) {
        await page.getByRole('button', { name: t('overlays.preview.replay') }).click();
        await page.waitForTimeout(PAUSE_MS.replayGap);
      }
    }
    await page.waitForTimeout(PAUSE_MS.transitionEnd);
  });
  await test.step('stop sampling and expect no overlapping or off-center cards', async () => {
    const violations = await page.evaluate(() => {
      window.stopWidgetMonitor();
      return window.widgetTransitionViolations;
    });
    expect(violations).toEqual([]);
    await expect(page.locator(SEL.followCard)).toHaveCount(1);
  });
});

test('all widget previews render locally without a gateway and replay', async ({ page }, testInfo) => {
  const consoleCapture = await installFakeHost(page, emptyState(), { theme: 'dark' });
  const gatewayRequests: string[] = [];
  page.on('request', (request) => {
    if (request.url().includes(':17452')) gatewayRequests.push(request.url());
  });
  await openApp(page);
  await page.getByRole('link', { name: t('navigation.overlays'), exact: true }).click();
  await page.getByRole('button', { name: t('overlays.source.title'), exact: true }).click();
  await expect(page.getByRole('button', { name: t('overlays.source.copy'), exact: true })).toBeDisabled();
  await page.getByRole('button', { name: t('common.close'), exact: true }).click();
  for (const [label, kind, selector] of [
    [t('overlays.kinds.follow.name'), 'follow', '.overlay-item-card'],
    ['Gift alert', 'gift', '.overlay-item-card'],
    [t('overlays.kinds.chat.name'), 'chat', '.overlay-item-card'],
    [t('overlays.kinds.share.name'), 'share', '.overlay-item-card'],
    [t('overlays.kinds.subscribe.name'), 'subscribe', '.overlay-item-card'],
  ] as const) {
    await chooseOverlayKind(page, label);
    await expect(page.locator(SEL.widgetHost)).toHaveAttribute('data-widget', defined(kind));
    await expect(page.locator(defined(selector)).first()).toBeVisible();
    await page.getByRole('button', { name: t('overlays.preview.replay') }).click();
    await expect(page.locator(defined(selector)).first()).toBeVisible();
    await expect(page.locator(SEL.widgetHost)).toHaveCount(1);
  }
  // The sample must remain visible beyond the normal subscription duration.
  await page.waitForTimeout(PAUSE_MS.pastSubscriptionAlert);
  await expect(page.locator(SEL.subscribeCard)).toBeVisible();
  await expect(page.locator('.overlay-preview__canvas iframe')).toHaveCount(0);
  expect(gatewayRequests).toEqual([]);
  await page.screenshot({ path: testInfo.outputPath('widgets-preview.png') });
  await page.setViewportSize({ width: 520, height: 800 });
  await page.getByRole('button', { name: t('overlays.preview.title'), exact: true }).click();
  const preview = await page.locator('.overlay-preview__canvas').boundingBox();
  const card = await page.locator(SEL.subscribeCard).boundingBox();
  expect(defined(card).width).toBeLessThanOrEqual(defined(preview).width);
  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});
