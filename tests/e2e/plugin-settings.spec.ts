import { translator } from '../../src/web/shared/i18n/test-message.ts';
import { expect, test } from '@playwright/test';

import { assertNoUnhandledCalls, installFakeHost, openApp, readHostState } from './fixtures/tiktools-host.ts';
import { SONICBOOM_ID, sonicboomSettings } from './fixtures/plugins.ts';
import { sonicboomConnectedState } from './fixtures/states.ts';
import { PLUGIN_SETTINGS_CLASSES } from '../../src/web/features/configure-plugin-settings/ui/plugin-settings-classes.ts';
import { ROUTE } from '../shared/index.ts';

const t = translator();

/**
 * Settings presets: the manifest ships coherent value bundles in uiHints and
 * the editor renders them as one-click buttons. The moderation strictness
 * levels are the driving case — strict must turn medium-severity suppression
 * on everywhere in a single click.
 */
function presetState() {
  const state = sonicboomConnectedState();
  state.pluginSettings[SONICBOOM_ID] = sonicboomSettings({
    schema: {
      type: 'object',
      properties: {
        highSeverityAction: { type: 'string', default: 'feed-tts', enum: ['none', 'tts', 'feed-tts'] },
        mediumSeverityAction: { type: 'string', default: 'none', enum: ['none', 'tts', 'feed-tts'] },
      },
    },
    uiHints: {
      presets: [
        {
          id: 'lenient',
          label: { default: 'Lenient' },
          hint: { default: 'Only high-severity verdicts are suppressed.' },
          values: { highSeverityAction: 'feed-tts', mediumSeverityAction: 'none' },
        },
        {
          id: 'strict',
          label: { default: 'Strict' },
          hint: { default: 'Medium and high severity are both suppressed everywhere.' },
          values: { highSeverityAction: 'feed-tts', mediumSeverityAction: 'feed-tts' },
        },
      ],
    },
    values: { highSeverityAction: 'feed-tts', mediumSeverityAction: 'none' },
  });
  return state;
}

test('settings presets apply their values in one click and save together', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, presetState());
  await openApp(page, ROUTE.plugins);

  // Open the plugin details from the catalog and switch to the settings tab.
  await page.getByRole('button', { name: /SonicBoom Server/ }).first().click();
  await page.getByRole('tab', { name: t('plugins.details.tabs.settings') }).click();

  // Both presets render as posture choices with their hints; nothing is dirty yet.
  const strict = page.getByRole('radio', { name: /Strict/ });
  await expect(page.getByRole('radio', { name: /Lenient/ })).toBeVisible();
  await expect(strict).toBeVisible();
  await expect(strict).toContainText('Medium and high severity are both suppressed everywhere.');
  const save = page.getByRole('button', { name: t('plugins.settings.save'), exact: true });
  await expect(save).toBeDisabled();

  // One click on Strict rewrites the draft: save becomes available and the
  // medium-severity select shows the suppressed value.
  await strict.click();
  await expect(save).toBeEnabled();

  await save.click();
  await expect
    .poll(async () => {
      const state = await readHostState(page);
      return state.calls.filter((call) => call.method === 'plugins.settings.set').length;
    })
    .toBe(1);
  const state = await readHostState(page);
  const saved = state.calls.find((call) => call.method === 'plugins.settings.set');
  expect(saved?.params['pluginId']).toBe(SONICBOOM_ID);
  expect(saved?.params['values']).toMatchObject({
    highSeverityAction: 'feed-tts',
    mediumSeverityAction: 'feed-tts',
  });

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});

test('a plugin without presets renders no preset buttons', async ({ page }) => {
  const consoleCapture = await installFakeHost(page, sonicboomConnectedState());
  await openApp(page, ROUTE.plugins);

  await page.getByRole('button', { name: /SonicBoom Server/ }).first().click();
  await page.getByRole('tab', { name: t('plugins.details.tabs.settings') }).click();

  await expect(page.locator(`.${PLUGIN_SETTINGS_CLASSES.presets}`)).toHaveCount(0);
  await expect(page.getByRole('button', { name: t('plugins.settings.save'), exact: true })).toBeVisible();

  await assertNoUnhandledCalls(page);
  consoleCapture.assertClean();
});
