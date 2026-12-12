# Agent notes

## Git

- Never add `Co-Authored-By` (or any co-author trailer) to commits in this repository.
- Commits carry no agent attribution, but agent-authored issues and pull
  requests must. End every issue or PR body an agent creates with an
  attribution footer naming the agent and whether the content was automated:
  `Created automatically by an AI coding agent: <agent name>.` when a human
  did not write or send it, or `Created by a human, with help from an AI
  coding agent (not automated): <agent name>.` when a human authored and
  sent it with agent assistance. On later edits preserve the original
  attribution and append `Edited automatically by an AI coding agent: <agent name>.`
  for automated edits, or identify the human-assisted edit accordingly.

## Language

- Write commits, pull requests, code comments and agent-facing docs in
  English by default. Use other languages for localized content, quotes
  or when explicitly requested.
- Write every GitHub issue — title and body, whether newly created or edited — in
  English, always. Do not file issues in Spanish or any other language, and
  translate an existing non-English issue to English when editing it, preserving
  its meaning, code blocks, identifiers, links, labels, and checklists. The only
  exceptions are quoted user- or upstream-reported text and localized user-facing
  content.

## Language

- Write every GitHub issue — title and body, whether newly created or edited — in
  English, always. Do not file issues in Spanish or any other language, and
  translate an existing non-English issue to English when editing it, preserving
  its meaning, code blocks, identifiers, links, labels, and checklists. The only
  exceptions are quoted user- or upstream-reported text and localized user-facing
  content.

## Dev control CLI

- `bun run tiktools <args>` is the control CLI passthrough (`scripts/task.ts cli`): it runs
  `target/debug/tiktools` forwarding every argument and propagating the exact exit code. The
  binary is built only when missing — cargo's freshness check costs minutes on this machine,
  so after editing Rust crates rebuild explicitly with
  `bun scripts/task.ts rust build -p tiktools-cli`.
- Do not symlink the binary into `~/.local/bin` and do not `cargo install --path
  crates/tiktools-cli`: both diverge silently from the checkout the developer is actually
  testing, and production usage goes through the packaged AppImage anyway.
- Control commands need a running host; for headless use start one with
  `bun run tiktools host --ipc` (refuses to start if one is already running).

## Resource constraints

- This machine has **12 logical CPUs but only 14 GiB RAM** — memory, not CPU,
  is the constraint (`nproc` prints 2 only because `OMP_NUM_THREADS=2` is set
  in the environment; there is no cgroup CPU quota). Never run heavy
  verification steps (frontend-lint, cargo test, vitest, contracts) in
  parallel background shells — run them strictly one at a time. Parallel runs
  already triggered systemd-oomd kills that took down the whole IDE.
- If the user runs OBS/Discord or other heavy apps, prefer the lightest
  verification that covers the change instead of the full matrix.

## Verification

- Rust: `cargo test -p tiktools-core`, `cargo test -p tiktools-contracts`, `cargo test -p tiktools-plugin-api`, `cargo clippy`
- Web: `bun scripts/task.ts frontend-lint` (oxlint-vize + lint-custom + vue-tsc), `bun scripts/task.ts test web <filter>`
- Contracts: `bun run check`

## Forge: feedback loop for actions and toolkits

Forge keeps this project fast instead of carrying deprecated or slow toolkits by
habit. It audits every GitHub Actions workflow (`.github/workflows/`) and every
toolkit they pin, measures before and after each change, and replaces a toolkit
only with evidence of maintenance, deprecation state, and measured time.

- The tracking issue is [RemakeLive/TikTools-app#159](https://github.com/RemakeLive/TikTools-app/issues/159).
  Keep it as the parent for Forge work; after the docs-only first step, change
  one workflow per PR.
- Rust test-suite and CI optimization, including extracting stable toolkits
  into cached standalone repositories, is tracked in
  [RemakeLive/TikTools-app#161](https://github.com/RemakeLive/TikTools-app/issues/161).
- Report suspected vulnerabilities privately to the responsible maintainers
  through their security policy or private vulnerability reporting channel.
  If neither is available, ask the user for a private route. Keep sensitive
  details out of public issues, PRs and upstream reports until disclosure is
  coordinated. This takes precedence over the public reporting rules below.
- When you find any problem, bug, divergence, or future improvement — in
  actions, toolkits, dependencies, or unrelated code you happened to inspect —
  do not silence it and do not just mention it in chat. Create a GitHub issue
  in RemakeLive/TikTools-app, label it `pending` (plus `forge` when it belongs to
  Forge), and link it in your handoff. If it is already tracked, link the
  existing issue and add any missing labels instead of duplicating it.
- When the cause belongs to another project, also report it upstream (issue,
  and a PR when the fix is small) and link the upstream report from the local
  pending issue. The local issue stays `pending` until there is an upstream
  answer or a local fix; removing the label is the resolution, not filing it.
- Never silence a divergence locally (ignore comments, lint exclusions,
  timeout bumps, dependency pins) without linking the local pending issue
  and, when applicable, the upstream report.
- Record measured durations when you change a workflow. A slower or equal
  result is not an optimization, however modern the replacement looks.

## Experimental Vize typecheck (upstream collaboration)

- `bun scripts/task.ts frontend-typecheck:vize` typechecks `.vue` files through
  [Vize](https://github.com/ubugeeei-prod/vize)'s content mapper on TypeScript
  7.1 beta (`tsconfig.vize.json`, aliased package `typescript-vize` — the main
  `typescript` dependency stays on the line `vue-tsc` needs).
- **The Vize typecheck is the gate** inside `frontend-lint` (inverted after
  measuring zero divergences against vue-tsc across the whole codebase).
  `bun scripts/task.ts frontend-typecheck:full` keeps the vue-tsc run
  available — run it periodically (weekly, before releases) and any
  divergence is an upstream report, never a local silence.
- Measured on this machine: ~5 s vs ~37 s for `vue-tsc` (7x+).
- **Reporting policy — this is a collaboration with upstream, not just a tool:**
  - Every failure or divergence from `vue-tsc` must be reported: minimize a
    repro, then open an issue at https://github.com/ubugeeei-prod/vize/issues
    (or microsoft/typescript-go when the divergence is TS6-vs-TS7 behavior,
    visible because it also reproduces without any `.vue` file involved).
  - After opening the issue, evaluate whether it warrants a PR: if the fix is
    small and clearly understood, implement it upstream and link the PR from
    the issue; if not, say so in the issue and move on.
  - Never silence a divergence locally (no `// @ts-ignore`, no config
    exclusions) without linking the upstream issue in a comment.
- Version policy: `vize` and `typescript-vize` are pinned exact. Bump them
  deliberately every couple of weeks as part of the collaboration — never
  float. Before adopting a bump, run both typecheckers and diff the output.

## Linting: oxlint + vize (eslint retired)

- Linting runs through `oxlint-vize` (oxlint 1.x + oxlint-plugin-vize native Vue
  template rules) configured in `.oxlintrc.json`; eslint, typescript-eslint,
  eslint-plugin-vue and vue-eslint-parser were removed entirely.
- `scripts/lint-custom.ts` carries the two project-specific enforcements
  oxlint cannot express (no `<details>`/`<summary>` in templates — use
  BaseDisclosure; no hardcoded locale ternaries in tests — use testMessage).
  Retire it if upstream gains equivalent rule support.
- `src` is linted in its own invocation because the vize bridge fails on
  HTML-bearing trees combined with other targets — reported upstream as
  https://github.com/ubugeeei-prod/vize/issues/13652. Revisit once fixed.
- Same collaboration policy as the typecheck: every oxlint/vize divergence or
  false positive gets an upstream issue, then an evaluation of whether it
  warrants a PR. Never silence one locally without linking the issue.
- Version matrix is pinned exact: oxlint + oxlint-plugin-vize + vize. The
  bridge validates specific oxlint versions — bump them together, never
  independently, and rerun the full lint before adopting.

## Intro video (demo showcase)

- The landing tour is the demo's own `?showcase=1` mode (`src/web/demo/showcase`), so the video is a
  recording of the real UI. After `TIKTOOLS_SITE_ALLOW_DIRTY=1 bun scripts/task.ts site build`, run
  `bun scripts/task.ts site record-intro` (needs `bunx playwright install chromium --only-shell` and
  `ffmpeg`). It writes `dist/intro-video/{intro.mp4,intro.webp,poster.png}`; copy `intro.webp` to
  `assets/` for the README and attach `intro.mp4` to the release.
- The showcase has no animation of its own for view changes: the app's screen transition (below) plays when the
  director navigates. Do not reintroduce `document.startViewTransition`: it crashed headless Chromium inside the
  scaled docs iframe and is missing from older WebKitGTK.

## Site e2e speed

- `playwright.site.config.ts` runs 2 workers (one per CPU), reduced motion, and no tracing or
  failure screenshots. A full run of 200 tests takes about 2 minutes; it was 3.5 minutes before.
- Debugging: `TIKTOOLS_E2E_DEBUG=1` turns tracing, failure screenshots and the `/tmp` review
  artifacts (`qaScreenshot`, `qaWrite` in `tests/site/support/qa.ts`) back on.
  `TIKTOOLS_E2E_WORKERS=n` overrides the worker count.
- A spec that tests motion opts back in (`test.use({ reducedMotion: 'no-preference' })` or
  `page.emulateMedia`). Tests that only need the tour to progress add `pace=4` to the showcase URL.
- Prefer one generated test per case (`for (const id of ids) test(...)`) over a loop inside a test, so
  the two workers share the work and a failure names its case.
- Frame commands (`showcase-goto`, ...) are ignored until the demo reports ready: wait for a rendered
  event (`expectFirstChatMessage`) before sending one.
- While iterating, `bunx playwright test -c playwright.site.config.ts --only-changed[=<ref>]` runs
  only the spec files whose import graph touches the changed files (e.g. a tour definition selects
  `tours.spec.ts`). It cannot see code the browser loads from the built site (demo, landing), so run the
  full suite before committing a frontend change.

## App e2e (`tests/e2e`, fake host)

- The fake host defines `window.ipc`, so the app renders in native-chrome mode: the in-page menu bar is
  hidden and menu actions arrive as pushes. Drive them with
  `emitPush(page, { type: 'shell-menu-action', id: 'locale:es' | 'toggle-sidebar' | ... })`.
- The fake host script that runs in the page lives in `fixtures/host-init.js` (loaded with
  `page.addInitScript({ path })`), so oxlint and the editor see it. A stray brace still breaks every spec at once
  (the symptom is a 30 s `waitForFrontend` timeout): check it with `node --check tests/e2e/fixtures/host-init.js`.
- Run the suite with `bunx playwright test` (about 2.5 minutes, one worker, shared dev server).

## Shared test tokens

- `tests/shared/` holds the identifiers tests repeat: `RPC` methods, `TOPIC`s, `EVENT_KIND`s, `PLUGIN_ID`s,
  `ACTION_TYPE`s, `ERROR_CODE`s, `ACCOUNT_STATE`s, `FIXTURE_ID`s, `ROUTE`s and `STORAGE_KEY`s. Import them
  (`import { RPC } from '.../tests/shared/index.ts'`) instead of retyping the string. Keep the module
  dependency-free: Playwright loads it in Node.
- `bun scripts/lint-custom.ts` (part of `frontend-lint`) fails a unit test that retypes one of these values.
  Add a new token to its group in `tests/shared` first; `tests/unit/shared/test-tokens.test.ts` pins values
  that mirror production (storage keys) and rejects duplicates.
- E2E specs share `tests/e2e/support/selectors.ts` (`SEL`, `PLUGIN_TITLE`) and `timeouts.ts` (`WAIT_MS`).
  Code that runs inside the page (`page.evaluate`, `addInitScript`, the fake host `host-init.js`) cannot see
  imports, so literals stay there.
- Typing: the tokens are `as const`. When a test needs a wider type (a mutable id, `.includes(method)` on a
  `string`), widen at the use site (`typeId: string = ...`, `[...] as string[]`), not in the token.
- Named pauses and limits: `PAUSE_MS`, `TEST_BUDGET_MS` (`tests/e2e/support/timeouts.ts`) and `LIMIT`
  (`tests/shared/limits.ts`, pinned to production by the token test). A real-time `waitForTimeout` needs a
  named entry that says what it waits for.
- `bun scripts/test-literals.ts [--dir=tests/unit] [--threshold=5] [--fail]` lists what is still repeated. i18n keys,
  DOM attribute names and the fixture data it names are ignored on purpose.


## Readable tests

- `scripts/lint-custom.ts` (part of `frontend-lint`) fails a test with a line over 160 characters or two
  statements on one line. There is no formatter for tests, so write them already broken up: one
  statement per line, one argument or property per line when a call does not fit.
- A test longer than about 40 lines should show its phases: `await test.step('what happens', ...)` in
  Playwright specs, `// Arrange` / `// Act` / `// Assert` (or a plain description of the scenario step) in
  unit tests. Say why the step matters, not what the code literally does. Prefer splitting into separate
  tests when the phases do not share state.
- Titles say the behavior and the condition ("empties the feed when Clear feed is pressed"), not
  "works" or "is idempotent".
- Declare helpers such as `const t = ...` after the imports.
- Tests and test fixtures (`tests/**`, `src/**/testing/**`) contain no type assertions and no non-null `!`: oxlint's
  `consistent-type-assertions` (style `never`) fails `frontend-lint`; only `as const` is allowed. Instead of
  `value as Foo`:
  - annotate (`const data: Foo = JSON.parse(text)`) or use `satisfies`;
  - build complete objects with the builders in `tests/unit/support` (`liveEvent`, `liveAction`, `actionType`,
    `pluginStatus`, `automationEdit`, ...) rather than a partial plus a cast;
  - narrow with a runtime guard: `expectElement` / `toElement` (`tests/unit/support/dom.ts`),
    `parseRecord` / `isRecord` / `propertyOf` (`json.ts`), or VTU generics (`wrapper.get<HTMLInputElement>('input')`);
  - make fakes real: a class that `implements` the interface, `vi.stubGlobal`, `new DOMRect(...)`,
    `createFakeControlClient`; call erased handlers with `Reflect.apply`, and use `Reflect.get/set` for page
    globals inside `page.evaluate`;
  - fix the fixture type once (a generic `onTopic<T>`, `emit(topic, data: unknown)`) instead of every call site;
  - replace `value!` with `defined(value, 'what it is')` from `tests/shared` (throws a readable error when missing);
    inside `page.evaluate` use a guard that throws, because page code cannot import.

## Motion

- Tokens live in `src/web/app/styles/tokens.css`: `--duration-fast|normal|slow`, `--ease-out|in`, `--motion-shift`.
  `prefers-reduced-motion` sets every duration and the shift to 0, so CSS and `shared/lib/motion.ts` (which reads the
  tokens for Web Animations) switch off together. Do not hardcode durations in components.
- Screen changes: `AppShell.vue` wraps the kept-alive route view in `<Transition name="screen" mode="out-in">`
  (`layout/screen-transition.css`). New screens fade and settle 8px, from below when moving down the sidebar and from
  above when moving up (`app/model/screen-motion.ts`). Only opacity and transform animate. A page needs ONE root element.
- Sub-tabs: `BaseTabs` slides one accent line under the selected tab and fades the new panel in with
  `shared/lib/motion.ts#enter`, without remounting the slot (state survives).
- Floating UI (menus, listboxes, tooltips, floating panels, toasts): `app/styles/motion.css`. It animates the individual
  `translate` property, because many of these are positioned through an inline `transform`.
- Specs: `playwright.config.ts` runs with `reducedMotion: 'reduce'` so end-state assertions stay instant; a spec that
  tests motion opts in with `test.use({ reducedMotion: 'no-preference' })` (see `tests/e2e/motion.spec.ts`).

## Finding duplicated code

- There is no clone detector in the repo. When asked to DRY, compare files that look alike by hand: normalise lines
  (trim, drop imports and braces), hash windows of 8 lines across `src/web`, and read the groups that repeat in
  more than one file. Ignore generated files, locale catalogs, icon components and fixtures.
- Shared pieces added from the last pass: `AutomationLibraryTable` (events and actions tables), `RecordEditorActions`
  (editor header buttons), `AnalyticsSlotChart` (hourly and weekday charts), `useEventDisplay` (feed card and row),
  `BaseBackButton`, and the `.popup-list` surface in `app/styles/popup.css`.

## Guided tours (shared engine)

- Tours live in `src/web/features/guided-help/tours/` (one module each) and run through `model/coordinator.ts` on the shared dependency-free engine in `packages/plugin-ui/src/tour.ts`. A step's
  zone (`toolbar`, `tabs`, `list`, `editor`, ...) comes from `model/guide-targets.ts`.
- When a step lands in another zone, or its prepare action changed what is on screen, the popover opens with a
  `.tiktools-guide__note` ("Now in: Editor", "Back to: List"). The copy is in `controlCopy` (`model/define-tour.ts`), six locales.
- The progress counter counts only steps that apply. A step skipped because it is unavailable or its target is missing leaves
  the total, and the next popover says how many were skipped.
- A route change or an open dialog does not end a guide silently: the coordinator reports a `GuidePause` through
  `onPausedChange`, `pausedGuide` holds it and `GuidePausedNotice` (mounted in `AppNotifications`) offers "Resume", which
  reopens the step it stopped on. The user closing the guide never produces a pause.
- Coverage: `tests/unit/web/features/guided-help` (coordinator, contract, notice) and `tests/site/tours.spec.ts`, which walks
  every demo tour step by step. `cloudOverlays`, `backup`, `backupRestore` and `rankings` are not in the demo, so only the
  unit contract covers them.
- Docs coverage: `bun docs/scripts/check.ts` fails when a demo tour is not embedded (`<TourFrame id="...">`) in at least one
  article of every locale. Add the embed to the article of that feature, then run `bun docs/scripts/record-review.ts user/<article>.md`.
  Do not add embeds to `user/live/feed.md` or `user/first-live.md`: the landing learning paths expect exactly one and two
  demo panels there (`tests/site/interactive-guides.spec.ts`).

