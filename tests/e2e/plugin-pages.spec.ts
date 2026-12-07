import {  } from '../../src/web/shared/testing/host-messages.ts';
import { translator } from '../../src/web/shared/i18n/test-message.ts';
import { expect, test } from '@playwright/test';

import { assertNoUnhandledCalls, installFakeHost, openApp, readHostState } from './fixtures/tiktools-host.ts';
import { PLUGIN_PAGE_CLASSES } from '../../src/web/pages/plugin-page/ui/plugin-page-classes.ts';
import { PLUGIN_NODE_CLASSES } from '../../src/web/widgets/plugin-page/ui/plugin-node-classes.ts';
import { SONICBOOM_ID, VOICES_SOURCE } from './fixtures/plugins.ts';
import {
  formPageState,
  listPageState,
  optionFailureState,
  scopedDeclarativePageState,
  textPageState,
  typedDeclarativePageState,
} from './fixtures/states.ts';

const t = translator();

async function openPluginTab(page: Parameters<typeof installFakeHost>[0], name: string) {
  const tab = page.getByRole('link', { name });
  await expect(tab).toBeVisible();
  await tab.click();
  await expect(tab).toHaveAttribute('aria-current', 'page');
}

test('declarative form page renders and saves settings', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, formPageState());
  await openApp(page);
  await openPluginTab(page, 'Server settings');

  await expect(page.getByRole('heading', { name: 'Server settings' }).first()).toBeVisible();
  const urlField = page.locator('input').first();
  await expect(urlField).toBeVisible();
  await urlField.fill('http://127.0.0.1:19999');
  await page.getByRole('button', { name: t('plugins.page.save') }).click();

  await expect
    .poll(async () => {
      const state = await readHostState(page);
      return state.calls.filter((call) => call.method === 'plugins.settings.set').length;
    })
    .toBe(1);
  const state = await readHostState(page);
  const saved = state.calls.find((call) => call.method === 'plugins.settings.set');
  expect(saved?.params['pluginId']).toBe(SONICBOOM_ID);
  expect(saved?.params['values']).toMatchObject({ serverUrl: 'http://127.0.0.1:19999' });

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('dynamic list page renders rows and refreshes', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, listPageState());
  await openApp(page);
  await openPluginTab(page, 'Voices');

  await expect(page.getByRole('heading', { name: 'Voices' }).first()).toBeVisible();
  await expect(page.getByText('M1').first()).toBeVisible();
  await expect(page.getByText('F2').first()).toBeVisible();

  await page.getByRole('button', { name: 'Refresh' }).click();
  await expect
    .poll(async () => {
      const state = await readHostState(page);
      return state.calls.filter(
        (call) =>
          call.method === 'plugins.options' && call.params['source'] === VOICES_SOURCE,
      ).length;
    })
    .toBeGreaterThanOrEqual(2);

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('typed declarative ui page creates its own tab and renders its body', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, typedDeclarativePageState());
  await openApp(page);
  await openPluginTab(page, 'Twitch chat');

  await expect(page.getByRole('heading', { name: 'Twitch chat' }).first()).toBeVisible();
  await expect(page.getByText('Public Twitch chat is ready.')).toBeVisible();

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('scoped declarative styles stay inside the plugin document boundary', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, scopedDeclarativePageState());
  await openApp(page);
  await openPluginTab(page, 'Twitch chat');

  const copy = page.locator(`.${PLUGIN_NODE_CLASSES.copy}`).first();
  await expect(copy).toBeVisible();
  await expect
    .poll(async () => copy.evaluate((element) => getComputedStyle(element).color))
    .toBe('rgb(1, 2, 3)');

  const scopeBoundary = page.locator('[data-plugin-scope]');
  await expect(scopeBoundary).toHaveCount(1);
  const outsideCopy = await page.evaluate(({ copyClass, pluginId }) => {
    const outside = document.createElement('p');
    outside.className = copyClass;
    outside.textContent = 'outside plugin scope';
    const otherScope = document.createElement('div');
    otherScope.dataset['pluginScope'] = 'other.plugin';
    otherScope.append(outside);
    document.body.append(otherScope);
    return {
      outside: getComputedStyle(outside).color,
      body: getComputedStyle(document.body).backgroundColor,
      pluginId,
    };
  }, { copyClass: PLUGIN_NODE_CLASSES.copy, pluginId: SONICBOOM_ID });

  expect(outsideCopy.outside).not.toBe('rgb(1, 2, 3)');
  expect(outsideCopy.body).not.toBe('rgb(4, 5, 6)');

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('text page renders manifest copy as plain text', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, textPageState());
  await openApp(page);
  await openPluginTab(page, 'About');

  await expect(page.locator(`.${PLUGIN_PAGE_CLASSES.panelFill}`)).toBeVisible();
  await expect(page.locator(`.${PLUGIN_NODE_CLASSES.text}`)).toBeVisible();

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('option-source failure shows an error but keeps the page usable', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, optionFailureState());
  await openApp(page);
  await openPluginTab(page, 'Voices');

  await expect(page.getByRole('heading', { name: 'Voices' }).first()).toBeVisible();
  await expect(page.getByRole('status').filter({ hasText: 'option source exploded' })).toContainText('option source exploded');
  // Refresh stays available; the rest of the page did not crash.
  await expect(page.getByRole('button', { name: 'Refresh' })).toBeEnabled();

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});
