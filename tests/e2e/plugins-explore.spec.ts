import { translator } from '../../src/web/shared/i18n/test-message.ts';
import { expect, test } from '@playwright/test';

import { installFakeHost, openApp } from './fixtures/tiktools-host.ts';
import { emptyState } from './fixtures/states.ts';
import { FIXTURE_ID, ROUTE, RPC, defined } from '../shared/index.ts';
import { SEL } from './support/selectors.ts';

const t = translator();

/**
 * Plugins, Explore lists the Cloud catalog when the host announces `catalog.items`;
 * the rule templates dialog holds the Cloud library as a tab, and an old `?view=cloud` link opens it there.
 */

const sha = 'a'.repeat(64);
const wire = (kind: string, id: string, title: string) => ({
  identity: { kind, id },
  presentation: { title, summary: `${title} summary`, publisher: 'tiktools', categories: [] },
  compatibility: { targets: [] },
  releaseRef: kind === 'plugin' ? { type: 'pluginRelease', version: '1.4.2' } : { type: 'documentRevision', revision: 3, sha256: sha },
  publication: { yanked: false },
});

function catalogState() {
  const state = emptyState();
  state.announcedMethods = [RPC.catalogItems, RPC.catalogMine, RPC.catalogItem, 'cloudLibrary.list'];
  state.catalog = {
    items: [
      wire('plugin', 'tiktools.tts', 'Voice reader'),
      wire('template', 'tpl-gift', t('automations.builtinTemplates.giftSoundTitle')),
      wire('profile', FIXTURE_ID.prof1, 'Giftwall starter'),
    ],
    library: [
      {
        id: '00000000-0000-4000-8000-000000000001',
        kind: 'template',
        slug: 'gift',
        revision: '3',
        title: t('automations.builtinTemplates.giftSoundTitle'),
        sha256: sha,
        status: 'published',
      },
    ],
  };
  return state;
}

test('Explore shows the published plugin from the Cloud catalog', async ({ page }) => {
  const capture = await installFakeHost(page, catalogState());
  await openApp(page, ROUTE.plugins);
  await page.getByRole('tab', { name: /Explore/ }).click();
  await expect(page.locator(SEL.exploreRow)).toHaveCount(1);
  await expect(page.locator(SEL.exploreRow)).toContainText('Voice reader');
  await expect(page.getByText('marketplace', { exact: false })).toHaveCount(0);
  capture.assertClean();
});

test('Explore shows a neutral retry state when the Cloud is unreachable, and "nothing published" for an empty registry', async ({ page }) => {
  const state = catalogState();
  defined(state.catalog).error = { code: 'unavailable', message: 'cloud down', data: { cloud: { code: 'offline' } } };
  await installFakeHost(page, state);
  await openApp(page, ROUTE.plugins);
  await page.getByRole('tab', { name: /Explore/ }).click();
  await expect(page.getByText(t('exploreCatalog.unavailable'))).toBeVisible();
  await expect(page.getByRole('button', { name: t('exploreCatalog.retry') })).toBeVisible();
  delete defined(state.catalog).error;
  defined(state.catalog).items = [];
  defined(state.catalog).dataState = 'noActiveGeneration';
  await page.evaluate(
    (next) => Object.assign(window.__TIKTOOLS_E2E_STATE__, { catalog: next }),
    state.catalog,
  );
  await page.getByRole('button', { name: t('exploreCatalog.retry') }).click();
  await expect(page.getByText(t('exploreCatalog.nothingPublished'))).toBeVisible();
});

test('the templates dialog has Templates, Cloud and Import tabs, and ?view=cloud opens the Cloud one', async ({ page }) => {
  const capture = await installFakeHost(page, catalogState());
  await openApp(page, ROUTE.automationsCloud);
  const dialog = page.getByRole('dialog', { name: t('automations.templates.title') });
  await expect(dialog.getByRole('tab', { name: t('importDialog.cloudTab'), selected: true })).toBeVisible();
  await expect(dialog.getByText(t('automations.builtinTemplates.giftSoundTitle'))).toBeVisible();
  await expect(page.locator('.automation-library').getByRole('tab', { name: t('importDialog.cloudTab') })).toHaveCount(0);
  await dialog.getByRole('tab', { name: 'Import' }).click();
  await expect(dialog.getByText(t('importDialog.dropTitle'))).toBeVisible();
  capture.assertClean();
});

test('the plugins toolbar uses the narrow layout with overflow actions', async ({ page }) => {
  await page.setViewportSize({ width: 560, height: 760 });
  const capture = await installFakeHost(page, emptyState());
  await openApp(page, ROUTE.plugins);

  const search = page.getByRole('searchbox', { name: t('plugins.catalog.search') });
  await expect(search).toBeVisible();
  expect(defined(await search.boundingBox()).width).toBeGreaterThan(100);
  await expect(page.getByRole('button', { name: t('plugins.install.package') })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /Sync changes/ })).toHaveCount(0);

  const rescan = page.getByRole('button', { name: t('plugins.tools.rescan') });
  await expect(rescan).toBeVisible();
  expect(defined(await rescan.boundingBox()).width).toBeLessThan(48);
  const selectedLabel = page.getByRole('tab', { selected: true }).locator('.base-tabs__label');
  const browseLabel = page.getByRole('tab', { name: t(RPC.pluginsCatalogBrowse) }).locator('.base-tabs__label');
  expect(defined(await selectedLabel.boundingBox()).width).toBeGreaterThan(30);
  expect(defined(await browseLabel.boundingBox()).width).toBeLessThan(2);

  await page.getByRole('button', { name: t('syncChanges.more') }).click();
  await expect(page.getByRole('menuitem', { name: t('plugins.install.button') })).toBeVisible();
  await expect(page.getByRole('menuitem', { name: t('syncChanges.changes') })).toBeVisible();
  capture.assertClean();
});

test('the plugins toolbar keeps full tab labels on desktop and reflows the search row', async ({ page }) => {
  await page.setViewportSize({ width: 1166, height: 728 });
  const capture = await installFakeHost(page, emptyState());
  await openApp(page, ROUTE.plugins);

  const unselectedLabels = page.locator('[role="tab"][aria-selected="false"] .base-tabs__label');
  await expect(unselectedLabels).toHaveCount(3);
  for (const label of await unselectedLabels.all()) {
    expect(defined(await label.boundingBox()).width).toBeGreaterThan(30);
  }
  const search = page.getByRole('searchbox', { name: t('plugins.catalog.search') });
  await expect(search).toBeVisible();
  expect(defined(await search.boundingBox()).width).toBeGreaterThan(300);
  const rescan = page.getByRole('button', { name: t('plugins.tools.rescan') });
  await expect(rescan).toBeVisible();
  expect(defined(await rescan.boundingBox()).width).toBeGreaterThan(80);
  await expect(page.getByRole('button', { name: t('plugins.install.package') })).toBeVisible();
  await expect(page.getByRole('button', { name: /Sync changes/ })).toBeVisible();
  capture.assertClean();
});

test('the narrow overflow menu opens the plugin sync panel', async ({ page }) => {
  await page.setViewportSize({ width: 560, height: 760 });
  const state = emptyState();
  state.announcedMethods = [RPC.syncStatus, RPC.syncV2Section, RPC.syncV2ChangesList];
  state.sync = { signedIn: true, enabled: true, lastSyncedAt: null, entries: [], resolved: [] };
  const capture = await installFakeHost(page, state);
  await openApp(page, ROUTE.plugins);

  await page.getByRole('button', { name: t('syncChanges.more') }).click();
  await page.getByRole('menuitem', { name: t('syncChanges.changes') }).click();
  const title = `${t('syncChanges.title')} · ${t('syncChanges.scopes.plugins')}`;
  await expect(page.getByRole('dialog', { name: title })).toBeVisible();
  capture.assertClean();
});
