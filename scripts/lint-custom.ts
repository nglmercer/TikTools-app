#!/usr/bin/env bun
/**
 * Project-specific lint enforcements that oxlint cannot express as of 1.x
 * (no user-defined esquery selectors, no template-AST plugins). These run
 * next to `oxlint-vize` in `frontend-lint` and cost milliseconds.
 *
 * 1. `.vue` templates must not use native `<details>`/`<summary>` — the
 *    styled disclosure primitive is <BaseDisclosure>. Previously enforced
 *    through no-restricted-syntax VElement selectors in eslint.
 * 2. Tests must resolve translated text through testMessage(locale, key),
 *    never a `locale === 'x' ? 'literal'` ternary. Previously a
 *    no-restricted-syntax ConditionalExpression selector in eslint.
 * 3. Unit tests must take RPC methods, topics, event kinds, plugin ids, error codes, account states and
 *    fixture ids from tests/shared instead of retyping them (see scripts/test-literals.ts). E2E specs are
 *    exempt: page-side scripts cannot import, so their literals stay.
 * 4. Tests stay readable for review: lines of at most 160 characters and one statement per line
 *    (a `for (;;)` header is fine). There is no formatter for tests, so this keeps the diffs reviewable.
 * 5. `as unknown as` is a ratchet: the per-file counts below are the documented trust boundaries
 *    that remain after the typed-contract migration (host transport unions, generated literals,
 *    payloads validated downstream). Counts may shrink but never grow; a new boundary needs the
 *    same justification — validate the value or construct it instead of asserting it.
 *
 * If oxlint gains selector/plugin support for these (or vize grows native
 * template-element rules), this script should retire in their favor; track
 * upstream before extending it further.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import * as sharedTokens from '../tests/shared/index.ts';

const root = process.cwd();
const problems: string[] = [];

function* walk(dir: string): Generator<string> {
  for (const entry of readdirSync(dir)) {
    if (entry === 'node_modules' || entry === 'dist' || entry.startsWith('.')) continue;
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) yield* walk(path);
    else yield path;
  }
}

const lineOf = (text: string, index: number) => text.slice(0, index).split('\n').length;

// Native disclosure elements are banned in templates; a hit inside a script
// string is rare enough that flagging it is still acceptable (it should use
// the primitive too). Comments in templates with literal examples count as
// documentation, so `<details>` inside an HTML comment is ignored.
const DETAILS = /<(details|summary)[\s>/]/g;
for (const scope of ['src']) {
  for (const file of walk(join(root, scope))) {
    if (!file.endsWith('.vue')) continue;
    // Only the template region is enforced, matching the original template-AST
    // rule: mentions in script comments or documentation strings are fine.
    const source = readFileSync(file, 'utf8');
    const at = source.search(/<template[\s>]/);
    const template = source.match(/<template[\s\S]*?<\/template>/)?.[0] ?? '';
    const text = template.replace(/<!--[\s\S]*?-->/g, '');
    for (const match of text.matchAll(DETAILS)) {
      const line = at < 0 ? 1 : lineOf(source, at + match.index);
      problems.push(`${file}:${line} use <BaseDisclosure> instead of <${match[1]}>`);
    }
  }
}

// Hardcoded translated literals behind locale ternaries in tests.
const LOCALE_TERNARY = /\blocale\s*===?\s*['"][^'"]+['"]\s*\?\s*['"]/g;
for (const scope of ['tests', 'src']) {
  for (const file of walk(join(root, scope))) {
    if (!(file.includes('tests/') || file.endsWith('.test.ts'))) continue;
    if (!file.endsWith('.ts')) continue;
    const text = readFileSync(file, 'utf8');
    for (const match of text.matchAll(LOCALE_TERNARY)) {
      problems.push(`${file}:${lineOf(text, match.index)} use testMessage(locale, key) instead of a hardcoded translated string`);
    }
  }
}

const withoutLiterals = (line: string) => line
  .replace(/'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`/g, "''")
  .replace(/\/\/.*$/, '');

// Shared test tokens must not be retyped in unit, e2e or site tests.
const SHARED_GROUPS = ['RPC', 'TOPIC', 'EVENT_KIND', 'PLUGIN_ID', 'ACTION_TYPE', 'ACCOUNT_STATE', 'ERROR_CODE', 'FIXTURE_ID', 'STORAGE_KEY'] as const;
const sharedValues = new Map<string, string>();
for (const group of SHARED_GROUPS) for (const [key, value] of Object.entries(sharedTokens[group])) sharedValues.set(value as string, `${group}.${key}`);
const routeValues = new Map<string, string>();
for (const [key, value] of Object.entries(sharedTokens.ROUTE)) routeValues.set(value, `ROUTE.${key}`);
const IMPORT_OR_TYPE = /^\s*(import|export)\b.*\bfrom\b|^\s*(export\s+)?type\s|'\s*\|\s*'|`|vi\.mock\(/;
// Code that runs inside the page (page.evaluate, addInitScript, the fake host and the plugin frame script)
// cannot import tests/shared, so its literals stay. These two files are page code from top to bottom.
const PAGE_SIDE_FILES = ['tests/e2e/fixtures/tiktools-host.ts', 'tests/e2e/fixtures/plugin-frame.ts'];
const PAGE_CALL = /\b(evaluate|evaluateHandle|addInitScript|waitForFunction)\(/;
const parenDelta = (line: string) => {
  const code = withoutLiterals(line);
  return (code.match(/\(/g)?.length ?? 0) - (code.match(/\)/g)?.length ?? 0);
};
for (const scope of ['unit', 'e2e', 'site']) {
  for (const file of walk(join(root, 'tests', scope))) {
    if (!file.endsWith('.ts') || PAGE_SIDE_FILES.some((suffix) => file.endsWith(suffix))) continue;
    let pageDepth = 0;
    let inTemplate = false;
    readFileSync(file, 'utf8').split('\n').forEach((line, index) => {
      // A multi-line template literal in an e2e spec is a script sent to the page (a fake host layer).
      const wasInTemplate = inTemplate;
      if ((line.match(/(?<!\\)`/g)?.length ?? 0) % 2 === 1) inTemplate = !inTemplate;
      if (scope !== 'unit' && (wasInTemplate || inTemplate)) return;
      if (scope !== 'unit' && (pageDepth > 0 || PAGE_CALL.test(line))) {
        pageDepth = Math.max(0, pageDepth + parenDelta(line));
        return;
      }
      if (IMPORT_OR_TYPE.test(line)) return;
      for (const match of line.matchAll(/'([a-z][a-z0-9]*(?:[._:-][a-z0-9]+)+)'/g)) {
        const token = sharedValues.get(match[1]!);
        if (token) problems.push(`${file}:${index + 1} use ${token} from tests/shared instead of '${match[1]}'`);
      }
      for (const match of line.matchAll(/\.goto\(\s*'([^']+)'/g)) {
        const token = routeValues.get(match[1]!);
        if (token) problems.push(`${file}:${index + 1} use ${token} from tests/shared instead of '${match[1]}'`);
      }
    });
  }
}

// Readability: line length and one statement per line in tests.
const MAX_TEST_LINE = 160;
for (const file of walk(join(root, 'tests'))) {
  if (!file.endsWith('.ts') || file.includes('-snapshots')) continue;
  readFileSync(file, 'utf8').split('\n').forEach((line, index) => {
    const where = `${file}:${index + 1}`;
    if (line.length > MAX_TEST_LINE && !line.includes('http') && !/^\s*(import|export)\b/.test(line)) {
      problems.push(`${where} line has ${line.length} characters; split it (max ${MAX_TEST_LINE})`);
    }
    if (/^\s*(\*|\/\*|\/\/)/.test(line)) return;
    const code = withoutLiterals(line);
    if (/;\s+[^\s}/)]/.test(code) && !/\bfor\s*\(/.test(code)) problems.push(`${where} put each statement on its own line`);
  });
}

// `as unknown as` bypasses checking on both sides; it survives only where the
// value crosses a trust boundary the type system cannot express (a generated
// literal, a transport union, a payload re-validated downstream). Baseline is a
// ratchet: shrink it when a boundary disappears, never raise it.
const UNKNOWN_ASSERTION_BASELINE: Record<string, number> = {
  'src/automation/event-registry.ts': 1,
  'src/web/entities/overlay/api/cloud-overlays-api.ts': 1,
  'src/web/entities/rule-template/model/library-contracts.ts': 2,
  'src/web/shared/api/control-client.ts': 1,
};
const UNKNOWN_ASSERTION = /as\s+unknown\s+as\b/g;
for (const scope of ['src', 'packages']) {
  for (const file of walk(join(root, scope))) {
    if (!/\.(?:ts|vue|tsx)$/.test(file)) continue;
    const relative = file.slice(root.length + 1);
    const count = [...readFileSync(file, 'utf8').matchAll(UNKNOWN_ASSERTION)].length;
    const allowed = UNKNOWN_ASSERTION_BASELINE[relative] ?? 0;
    if (count > allowed) {
      problems.push(`${relative} has ${count} 'as unknown as' casts (baseline ${allowed}); validate the value or construct it instead`);
    }
  }
}

// Non-null assertions bypass `noUncheckedIndexedAccess` and optional checks.
// Most survivors are index reads inside algorithms whose bounds the loop
// invariant already proves; the ratchet keeps the count from growing while
// those are migrated to guards or local helpers. Strings and comments are
// stripped first, and only <script> blocks count in .vue files.
const NON_NULL_BASELINE: Record<string, number> = {
  'src/automation/behavior/filter-simulation.ts': 9,
  'src/pairing/pairing.ts': 1,
  'src/web/app/main.ts': 1,
  'src/web/demo/catalog/ComponentCatalog.vue': 2,
  'src/web/demo/fixtures/audience.ts': 3,
  'src/web/demo/mount-demo.ts': 1,
  'src/web/demo/runtime/host.ts': 6,
  'src/web/demo/showcase/director.ts': 1,
  'src/web/entities/analytics/lib/analytics-metrics.ts': 3,
  'src/web/entities/automation/lib/automation-records.ts': 2,
  'src/web/entities/automation/lib/conditions.ts': 2,
  'src/web/entities/automation/model/automation-record-gateway.ts': 1,
  'src/web/entities/automation/model/definition-contracts.ts': 2,
  'src/web/entities/automation/model/use-automation-text.ts': 1,
  'src/web/entities/live-event/lib/event-filter.ts': 1,
  'src/web/entities/live-event/lib/feed-motion.ts': 1,
  'src/web/entities/live-event/model/live-feed-state.ts': 6,
  'src/web/entities/live-room/model/discovery-state.ts': 1,
  'src/web/entities/ranking/model/feed-rankings.ts': 1,
  'src/web/entities/rule-template/lib/bounded-expansion.ts': 3,
  'src/web/entities/rule-template/lib/rule-templates.ts': 1,
  'src/web/entities/rule-template/model/library-contracts.ts': 1,
  'src/web/entities/rule-template/model/library-preview.ts': 1,
  'src/web/entities/viewer/lib/avatar-color.ts': 1,
  'src/web/features/cloud-account/ui/CloudPlanUsage.vue': 2,
  'src/web/features/cloud-library/ui/CloudLibrary.vue': 1,
  'src/web/features/edit-automation-event/model/use-condition-rows.ts': 1,
  'src/web/features/edit-automation-event/ui/ConditionsEditor.vue': 7,
  'src/web/features/edit-overlay-design/model/use-design-editor.ts': 4,
  'src/web/features/guided-help/model/coordinator.ts': 5,
  'src/web/features/guided-help/ui/GuideButton.vue': 3,
  'src/web/features/recover-owner-library/ui/OwnerLibraryReview.vue': 5,
  'src/web/features/review-automation-proposal/model/contracts.ts': 2,
  'src/web/features/sync-changes/model/use-sync-panel.ts': 15,
  'src/web/pages/analytics/ui/AnalyticsPage.vue': 2,
  'src/web/pages/automations/model/use-automation-record-session.ts': 3,
  'src/web/pages/automations/ui/automations-page-fixture.ts': 6,
  'src/web/pages/plugins/ui/plugins-page-fixture.ts': 4,
  'src/web/pages/rankings/ui/CompetitionDetail.vue': 2,
  'src/web/pages/rankings/ui/RankingsPage.vue': 1,
  'src/web/pages/ui-kit/ui/UiKitSync.vue': 1,
  'src/web/pages/ui-kit/ui/UiKitWorkspace.vue': 2,
  'src/web/shared/api/control-requests.ts': 1,
  'src/web/shared/api/session-recovery.ts': 1,
  'src/web/shared/i18n/i18n.ts': 1,
  'src/web/shared/i18n/test-message.ts': 2,
  'src/web/shared/lib/canonical-json.ts': 4,
  'src/web/shared/lib/sha256.ts': 8,
  'src/web/shared/ui/combo-box/BaseComboBox.vue': 1,
  'src/web/shared/ui/file-upload/BaseFileUpload.vue': 1,
  'src/web/shared/ui/json/json-diff-view.ts': 2,
  'src/web/shared/ui/json/json-diff.ts': 35,
  'src/web/shared/ui/json/json-tokens.ts': 2,
  'src/web/shared/ui/json/json-tree.ts': 1,
  'src/web/shared/ui/menu/MenuList.vue': 1,
  'src/web/shared/ui/segmented/BaseSegmented.vue': 1,
  'src/web/shared/ui/table/BaseTable.vue': 1,
  'src/widgets/runtime/compile-legacy.ts': 1,
  'src/widgets/runtime/render/RevealWheel.vue': 1,
  'src/widgets/sdk/text.ts': 1,
  'src/widgets/shared/ranking-controller.ts': 1,
};
const NON_NULL_ASSERTION = /(?<=[\w)\]"'`])!(?![=:])/g;
const stripLiterals = (line: string) => line
  .replace(/'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`/g, "''")
  .replace(/\/\/.*$/, '');
const SCRIPT_BLOCK = /<script[^>]*>([\s\S]*?)<\/script>/g;
for (const scope of ['src', 'packages']) {
  for (const file of walk(join(root, scope))) {
    if (!/\.(?:ts|vue|tsx)$/.test(file)) continue;
    const relative = file.slice(root.length + 1);
    let source = readFileSync(file, 'utf8');
    if (file.endsWith('.vue')) source = [...source.matchAll(SCRIPT_BLOCK)].map((m) => m[1]).join('\n');
    const count = source.split('\n').reduce((total, line) => total + [...stripLiterals(line).matchAll(NON_NULL_ASSERTION)].length, 0);
    const allowed = NON_NULL_BASELINE[relative] ?? 0;
    if (count > allowed) {
      problems.push(`${relative} has ${count} non-null assertions (baseline ${allowed}); guard the value or restructure the index access`);
    }
  }
}

// Plain `as` casts are the next-widest escape hatch after `as unknown as`:
// most are honest narrowing the compiler cannot prove (DOM queries, validated
// records, literal widening), but each one is a place a wrong type can slip
// through. The baseline is a ratchet — shrink it as casts are replaced by
// guards, precise generics or source-type fixes; never raise it. `as const`
// does not count. Strings, comments and Vue template text are stripped first.
const TYPE_ASSERTION_BASELINE: Record<string, number> = {
  'packages/plugin-ui/src/broker.ts': 18,
  'src/automation/behavior/action-config.ts': 4,
  'src/automation/behavior/fields.ts': 1,
  'src/automation/behavior/filter-simulation.ts': 5,
  'src/automation/behavior/schema.ts': 5,
  'src/automation/behavior/templates.ts': 2,
  'src/automation/event-emulation.ts': 1,
  'src/automation/event-registry.ts': 6,
  'src/automation/plugins/declarative.ts': 3,
  'src/automation/types.ts': 4,
  'src/pairing/pairing.ts': 2,
  'src/plugin-ui/actions.ts': 1,
  'src/plugin-ui/bindings.ts': 1,
  'src/plugin-ui/normalize.ts': 4,
  'src/shared/cloud-overlay-fragment.ts': 1,
  'src/shared/cloud-overlay-schema.ts': 5,
  'src/web/app/main.ts': 1,
  'src/web/app/model/use-app-runtime.ts': 1,
  'src/web/app/model/use-shell-navigation.ts': 1,
  'src/web/app/mount-workspace.ts': 1,
  'src/web/app/router/legacy-settings.ts': 1,
  'src/web/app/router/routes.ts': 1,
  'src/web/demo/DemoToolbar.vue': 6,
  'src/web/demo/catalog/ComponentCatalog.vue': 3,
  'src/web/demo/fixtures/base-host.ts': 1,
  'src/web/demo/frame-messages.ts': 6,
  'src/web/demo/mount-demo.ts': 3,
  'src/web/demo/runtime/host.ts': 5,
  'src/web/demo/runtime/live-discovery.ts': 1,
  'src/web/demo/runtime/transport.ts': 1,
  'src/web/demo/scenarios.ts': 1,
  'src/web/demo/tours.ts': 3,
  'src/web/demo/vendor/tiktok-live/events.ts': 1,
  'src/web/entities/analytics/lib/analytics-metrics.ts': 4,
  'src/web/entities/analytics/lib/use-chart-hover.ts': 1,
  'src/web/entities/analytics/ui/AnalyticsContributorsTable.vue': 1,
  'src/web/entities/analytics/ui/AnalyticsDailyChart.vue': 4,
  'src/web/entities/analytics/ui/AnalyticsSlotChart.vue': 2,
  'src/web/entities/analytics/ui/AnalyticsWeekdayChart.vue': 1,
  'src/web/entities/automation/lib/automation-records.ts': 3,
  'src/web/entities/automation/model/automation-execution.ts': 1,
  'src/web/entities/automation/model/automation-projection.ts': 1,
  'src/web/entities/automation/model/automation-record-gateway.ts': 2,
  'src/web/entities/automation/model/definition-contracts.ts': 3,
  'src/web/entities/automation/model/record-versions.ts': 2,
  'src/web/entities/catalog/api/catalog-api.ts': 3,
  'src/web/entities/catalog/model/catalog-store.ts': 1,
  'src/web/entities/cloud-bundles/api/bundles-api.ts': 2,
  'src/web/entities/cloud-bundles/api/lifecycle-api.ts': 2,
  'src/web/entities/cloud-bundles/model/apply-journal.ts': 2,
  'src/web/entities/cloud-bundles/model/bundles-store.ts': 5,
  'src/web/entities/cloud-integrations/api/integrations-api.ts': 2,
  'src/web/entities/cloud-library/api/library-wire.ts': 1,
  'src/web/entities/cloud-sync/lib/snapshot-store.ts': 1,
  'src/web/entities/cloud-sync/lib/sync-merge.ts': 1,
  'src/web/entities/live-event/lib/feed-history.ts': 2,
  'src/web/entities/overlay/api/cloud-overlays-api.ts': 2,
  'src/web/entities/overlay/lib/editor-history.ts': 2,
  'src/web/entities/overlay/lib/overlay-host.ts': 4,
  'src/web/entities/overlay/model/cloud-overlay-store.ts': 1,
  'src/web/entities/plugin-package/lib/install-error.ts': 1,
  'src/web/entities/plugin/api/plugin-webview-host.ts': 13,
  'src/web/entities/plugin/lib/plugin-menu.ts': 1,
  'src/web/entities/points/ui/LeaderboardTable.vue': 1,
  'src/web/entities/ranking/model/feed-rankings.ts': 2,
  'src/web/entities/rule-template/lib/bounded-expansion.ts': 7,
  'src/web/entities/rule-template/lib/profile-values.ts': 2,
  'src/web/entities/rule-template/lib/rule-profiles.ts': 1,
  'src/web/entities/rule-template/lib/rule-templates.ts': 8,
  'src/web/entities/rule-template/model/library-contracts.ts': 10,
  'src/web/entities/rule-template/model/library-journal.ts': 1,
  'src/web/entities/rule-template/model/profile-pack-storage.ts': 4,
  'src/web/entities/rule-template/model/rule-templates-state.ts': 1,
  'src/web/entities/runtime-global/api/globals-api.ts': 3,
  'src/web/entities/runtime-global/lib/runtime-variable.ts': 1,
  'src/web/features/app-updater/model/updater-store.ts': 1,
  'src/web/features/app-updater/ui/AppUpdater.vue': 2,
  'src/web/features/change-language/ui/LanguageSelect.vue': 2,
  'src/web/features/cloud-account/ui/CloudBackupSection.vue': 3,
  'src/web/features/cloud-overlays/ui/CloudOverlays.vue': 1,
  'src/web/features/cloud-sync/model/recovery-contracts.ts': 4,
  'src/web/features/cloud-sync/model/use-sync-v2.ts': 7,
  'src/web/features/configure-plugin-connection/ui/PluginConnectionEditor.vue': 2,
  'src/web/features/configure-plugin-settings/ui/PluginSettingsEditor.vue': 1,
  'src/web/features/edit-automation-event/ui/ConditionsEditor.vue': 1,
  'src/web/features/edit-automation-event/ui/EventConditionsSection.vue': 1,
  'src/web/features/edit-automation-event/ui/EventEditor.vue': 1,
  'src/web/features/edit-automation-event/ui/EventRunSection.vue': 1,
  'src/web/features/edit-overlay-design/lib/design-controls.ts': 9,
  'src/web/features/edit-overlay-design/ui/DesignInspector.vue': 2,
  'src/web/features/edit-overlay-design/ui/LayersEditor.vue': 1,
  'src/web/features/edit-overlay-design/ui/TextLinesEditor.vue': 3,
  'src/web/features/edit-runtime-globals/model/globals-draft.ts': 2,
  'src/web/features/guided-help/catalogs/index.ts': 1,
  'src/web/features/guided-help/model/define-tour.ts': 5,
  'src/web/features/guided-help/model/guide-targets.ts': 1,
  'src/web/features/guided-help/model/plugin-guides.ts': 1,
  'src/web/features/guided-help/model/progress.ts': 2,
  'src/web/features/guided-help/model/registry.ts': 3,
  'src/web/features/guided-help/model/tutorial-catalog.ts': 3,
  'src/web/features/guided-help/model/tutorial-taxonomy.ts': 1,
  'src/web/features/guided-help/model/use-tutorial-catalog.ts': 10,
  'src/web/features/guided-help/ui/GuideButton.vue': 2,
  'src/web/features/guided-help/ui/TutorialCatalogDialog.vue': 1,
  'src/web/features/guided-help/ui/tutorial-catalog/TutorialCategoryScreen.vue': 1,
  'src/web/features/guided-help/ui/tutorial-catalog/TutorialDemoPreview.vue': 1,
  'src/web/features/guided-help/ui/tutorial-catalog/TutorialStepPreview.vue': 1,
  'src/web/features/manage-automations/model/automation-sync-adapter.ts': 2,
  'src/web/features/manage-automations/model/use-automation-sync-adapter.ts': 2,
  'src/web/features/review-automation-approval/model/native-contracts.ts': 1,
  'src/web/features/review-automation-proposal/model/contracts.ts': 7,
  'src/web/features/sync-changes/ui/SyncPanel.vue': 2,
  'src/web/features/sync-changes/ui/SyncSetup.vue': 1,
  'src/web/pages/analytics/ui/AnalyticsPage.vue': 2,
  'src/web/pages/automations/model/use-automation-record-session.ts': 6,
  'src/web/pages/automations/ui/AutomationRecordEditor.vue': 2,
  'src/web/pages/automations/ui/automations-page-fixture.ts': 3,
  'src/web/pages/feed/ui/FeedPage.vue': 1,
  'src/web/pages/plugin-page/ui/PluginPage.vue': 1,
  'src/web/pages/plugins/ui/PluginsPage.vue': 1,
  'src/web/pages/plugins/ui/plugins-page-fixture.ts': 1,
  'src/web/pages/points/ui/PointsPage.vue': 1,
  'src/web/pages/rankings/lib/competition-draft.ts': 1,
  'src/web/pages/ui-kit/ui/UiKitWorkspace.vue': 2,
  'src/web/shared/api/cloud-failure.ts': 2,
  'src/web/shared/api/control-client.ts': 5,
  'src/web/shared/api/control-requests.ts': 1,
  'src/web/shared/diagnostics/DiagnosticsLog.vue': 1,
  'src/web/shared/diagnostics/DiagnosticsPanel.vue': 1,
  'src/web/shared/i18n/i18n.ts': 2,
  'src/web/shared/i18n/supported-locales.ts': 1,
  'src/web/shared/i18n/test-message.ts': 1,
  'src/web/shared/lib/canonical-json.ts': 1,
  'src/web/shared/lib/touch-gestures.ts': 6,
  'src/web/shared/lib/use-outside-pointer.ts': 1,
  'src/web/shared/lib/view-state.ts': 6,
  'src/web/shared/model/navigation-store.ts': 1,
  'src/web/shared/ui/combo-box/BaseCompactSelect.vue': 1,
  'src/web/shared/ui/file-drop/BaseFileDrop.vue': 1,
  'src/web/shared/ui/file-upload/BaseFileUpload.vue': 1,
  'src/web/shared/ui/json/BaseJsonEditor.vue': 1,
  'src/web/shared/ui/json/BaseJsonView.vue': 1,
  'src/web/shared/ui/json/json-tokens.ts': 2,
  'src/web/shared/ui/json/use-json-copy.ts': 2,
  'src/web/shared/ui/language-switcher/LanguageSwitcher.vue': 3,
  'src/web/shared/ui/markdown/BaseMarkdown.vue': 1,
  'src/web/shared/ui/markdown/MarkdownSpan.vue': 1,
  'src/web/shared/ui/menu/BaseContextMenu.vue': 1,
  'src/web/shared/ui/menu/BaseMenu.vue': 1,
  'src/web/shared/ui/schema-form/lib/schema-fields.ts': 1,
  'src/web/shared/ui/search-select/BaseSearchSelect.vue': 1,
  'src/web/shared/ui/splitter/BaseSplitter.vue': 1,
  'src/web/shared/ui/table/BaseTable.vue': 1,
  'src/web/shared/ui/toolbar/BaseToolbar.vue': 1,
  'src/web/widgets/app-menu-bar/ui/AppMenuBar.vue': 2,
  'src/web/widgets/automation-library/ui/AutomationLibrary.vue': 4,
  'src/web/widgets/live-feed/ui/LiveFeedPanel.vue': 1,
  'src/web/widgets/plugin-catalog/ui/PluginCatalog.vue': 2,
  'src/web/widgets/plugin-details/model/details-tab.ts': 1,
  'src/web/widgets/plugin-page/ui/PluginActionStatus.vue': 1,
  'src/web/widgets/points-leaderboard/ui/PointsLeaderboardPanel.vue': 1,
  'src/widgets/runtime/OverlayHost.vue': 1,
  'src/widgets/runtime/behavior/factory.ts': 1,
  'src/widgets/runtime/compile-cloud-v1.ts': 2,
  'src/widgets/runtime/compile-legacy.ts': 1,
  'src/widgets/runtime/editor-schema.ts': 1,
  'src/widgets/runtime/mount.ts': 2,
  'src/widgets/runtime/presets.ts': 3,
  'src/widgets/runtime/render/element-adapter.ts': 1,
  'src/widgets/runtime/validate.ts': 6,
  'src/widgets/sdk/design.ts': 11,
  'src/widgets/sdk/index.ts': 1,
  'src/widgets/sdk/layers.ts': 3,
  'src/widgets/sdk/test-hook.ts': 1,
  'src/widgets/sdk/text.ts': 1,
  'src/widgets/shared/alert-queue.ts': 1,
  'src/widgets/shared/clock.ts': 1,
  'src/widgets/shared/event-types.ts': 1,
  'src/widgets/shared/last-events.ts': 2,
  'src/widgets/shared/ranking-controller.ts': 5,
  'src/widgets/shared/reveal-controller.ts': 12,
  'src/widgets/shared/test-clock.ts': 1,
  'src/widgets/tests-gateway/gateway-harness.ts': 1,
  'src/widgets/tests-gateway/widget-protocol.e2e.ts': 1,
  'src/widgets/tests-gateway/widgets-gateway.e2e.ts': 1,
};
const TYPE_ASSERTION = /\bas\s+(?!const\b)[A-Za-z_$]/g;
const stripCommentsAndStrings = (src: string) => src
  .replace(/\/\*[\s\S]*?\*\//g, '')
  .replace(/'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`/g, "''")
  .replace(/\/\/.*$/gm, '');
const VUE_SCRIPT = /<script[^>]*>([\s\S]*?)<\/script>/g;
for (const scope of ['src', 'packages']) {
  for (const file of walk(join(root, scope))) {
    if (!/\.(?:ts|vue|tsx)$/.test(file)) continue;
    const relative = file.slice(root.length + 1);
    let source = readFileSync(file, 'utf8');
    if (file.endsWith('.vue')) source = [...source.matchAll(VUE_SCRIPT)].map((m) => m[1]).join('\n');
    const count = [...stripCommentsAndStrings(source).matchAll(TYPE_ASSERTION)].length;
    const allowed = TYPE_ASSERTION_BASELINE[relative] ?? 0;
    if (count > allowed) {
      problems.push(`${relative} has ${count} type assertions (baseline ${allowed}); narrow with a guard or fix the source type instead`);
    }
  }
}

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('custom lint checks passed');
