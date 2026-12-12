<span id="contributing-to-tiktools-"></span>

# Contributing to TikTools

This guide is for source contributors. TikTools uses Vue/Bun for the frontend
and a Rust Winit/Wry desktop host around AppCore. Keep changes focused and
preserve the shared typed control surface, runtime boundaries and existing
owners' work. User installation belongs in the
[user documentation](docs/content/en/user/installation.md).

<span id="supported-toolchain-"></span>

## Supported toolchain

- Bun 1.4.4, pinned by `package.json`, and Node.js compatible with the locked
  Vite toolchain.
- Rust 1.95.0 or newer. The workspace MSRV is 1.95; CI uses Rust 1.99.1.
- Windows: MSVC Build Tools, WebView2 and native Strawberry Perl for vendored
  OpenSSL. LLVM `lld-link` is optional; the Cargo wrapper discovers it when
  available. MSYS/Cygwin Perl is unsuitable for this MSVC build path.
- Linux desktop development: GTK 3, WebKitGTK 4.1, ALSA, appindicator, libxdo
  and `pkg-config` development packages. Use the current CI dependency list
  and [platform setup](docs/content/en/developer/setup.md).
- Android/Termux: use the native Android Rust toolchain and the
  [platform guide](docs/content/en/developer/platforms.md). Desktop WebView
  libraries are not prerequisites for the native CLI.

<span id="setup-and-checks-"></span>

## Setup and checks

Read applicable repository instructions, inspect `git status`, then install
the exact committed dependencies:

```sh
bun ci
```

Use `bun install` only for an intentional dependency change. Preserve both
lockfiles for unrelated work. The docs workspace keeps stable VitePress and
its Vite toolchain separate from the application toolchain.

Choose the appropriate edit loop:

```sh
bun run start                 # owned Vite + Wry desktop host (light build)
bun run dev                   # headless host + loopback browser adapter + Vite
bun scripts/task.ts serve     # frontend Vite server only
```

`start` can prepare plugins from a sibling `plugins-example-tiktools` checkout
or `TIKTOOLS_PLUGINS_REPO`. `TIKTOOLS_SKIP_DEV_PLUGINS=1` disables that
preparation; `dev` sets it automatically. Plugin sources, dependencies and
their tests belong to that separate repository. `build` compiles the app's
widgets, frontend and desktop binary without bundling external plugins.

Use an isolated `TIKTOOLS_HOME` for native tests or experiments. Stop a running
owner cleanly before starting a competing host, and use the same isolated home
from CLI terminals controlling that host.

Run focused checks during development:

```sh
bun run test web live-batch
bun run test bun automation
bun run test rust tiktools-core batched_likes --features native-tiktok
bun run test --changed
```

Before submitting application changes, run the relevant frontend and Rust
checks with committed lockfiles:

```sh
bun scripts/task.ts contracts --check
bun scripts/task.ts frontend-lint
bun scripts/task.ts frontend-test
bun scripts/task.ts frontend-build
bun scripts/task.ts rust fmt --all -- --check
bun scripts/task.ts rust-lint
bun scripts/task.ts rust test --workspace --locked -- --test-threads=1
```

For faster local iteration, `bun scripts/task.ts rust-test-sharded` runs the
suite under `cargo-nextest` when it is installed: every test gets its own
process (PID-scoped `TIKTOOLS_HOME`), and the scheduler work-steals across
`TIKTOOLS_RUST_TEST_POOL` workers (default 8). `TIKTOOLS_RUST_TEST_FILTER`
accepts comma-separated test-name substrings for incremental runs. Test runs
also export `TIKTOOLS_SQLITE_SYNCHRONOUS=OFF` (every crate's SQLite
connections skip fsyncs; process-death tests still survive because the page
cache outlives the killed process) and, on Linux, point `TMPDIR` at a
per-run `/dev/shm` directory so fixture files live on tmpfs instead of the
CoW root filesystem. Without nextest the script falls back to the legacy
runner, which builds once and runs each test binary in its own process while
keeping `--test-threads=1` inside each binary; `TIKTOOLS_RUST_TEST_SHARDS=0`
forces that path for A/B comparisons. A small, validated allowlist of
integration targets that use per-fixture state also runs their own cases
with 4 threads; everything else stays serial inside its binary. Large
binaries such as `tiktools-core` are partitioned with `--exact` into
separate processes (each with its own PID-scoped home) via
`TIKTOOLS_RUST_TEST_SHARDS`; this splits the test load without moving
private unit tests into integration crates. `TIKTOOLS_RUST_TEST_SHARD_THRESHOLD`
controls when partitioning kicks in. `TIKTOOLS_RUST_TEST_PARALLEL` can add
validated source paths to that allowlist. CI runs the same
`rust-test-sharded` task.

Use the narrow test runner or `bun run test --changed` while editing. The CI
scope selector omits native jobs for reviewed docs/frontend paths, retains all
gates for native/infrastructure/unknown changes, and fails closed when Git
comparison is unavailable. Reusable callers default to full validation; manual
CI accepts frontend/native/full. Keep SQLite/profile tests serial until their
shared resources are isolated. Site and release recovery run only manually;
recovery defaults to Linux verification without publication. Avoid dispatching
remote workflows for checks already established locally.

`frontend-lint` includes Vue type checking and package SDK/UI checks.
`bun run ci` also checks the signer revision, universal widget contracts,
native batched-like regression, optional local-browser adapter, sandbox API
verification and production application build. Browser tests use
`bun run test e2e`; follow the [testing guide](docs/content/en/developer/testing.md)
for built assets, Playwright browsers and fixture requirements.

Report what changed, which checks ran, their results and any remaining
environment limits. A filter that runs zero tests is not evidence. A fake-host
browser pass does not establish native Wry, real-account or physical two-PC
acceptance. Pull requests to `remake` run the applicable frontend, Rust,
desktop, MSRV and plugin-runtime jobs. The versioned CodeQL workflow runs on
release tags or manually, not on PRs. No dependency-review workflow is
versioned here; externally administered checks depend on repository policy.
Do not wait for a check this checkout does not configure.

For changes to the Rust TLS feature graph, run the opt-in provider check:

```sh
node scripts/verify-tls-providers.mjs
```

This inspects normal (non-dev) dependency features for both CLI and desktop,
using their production defaults and separately
`--no-default-features --features tls-ring`. The HTTPS fixture then runs the
shared startup/provider code in a fresh process for each provider, with a
temporary loopback server and private trust roots, and rejects an untrusted CA
and a wrong server name. It does not launch the desktop or alter system trust.
Use `--graphs-only` for just the fast graph check, or `--check-apps` to also
type-check both app binary targets in each configuration on the current host.
The latter needs the normal desktop build dependencies and does not establish
native GUI acceptance. No extra hosted workflows are required.

## Test text conventions

Tests must not hardcode translated UI copy: a wording change in any locale
would break unrelated assertions. Use `testMessage(locale, key)` from
`src/web/shared/i18n/test-message.ts` for text rendered by the app, including
labels, tooltips, dialog buttons and table headers. It resolves the six real
catalogs (plus CJK host messages), interpolates parameters and throws on an
unknown key. ESLint rejects string literals inside `locale === ...` ternaries
in test files.

Strings that do NOT belong in that helper:

- values owned by the host, a plugin or a native bridge (error texts, setup
  messages, descriptors) — put them in `src/web/shared/testing/host-messages.ts`
  with an explicit comment about their origin;
- fixture data such as record names, user-typed text, CSS selectors and
  JSON/protocol literals — keep them literal, preferably with a short comment
  explaining they are fixtures rather than UI copy;
- self-tests of the i18n system itself, which intentionally assert exact
  translations.

Prefer structural assertions (`code`, result objects, roles) over exact
message matching when the text comes from outside this repository.

## Documentation and demo maintenance

Temporary agent plans, handoff notes, audit results and benchmark logs belong
under the ignored `dist/reports/` directory, not in tracked documentation.
Move lasting instructions into the maintained guides and remove temporary
reports when their work is finished.

Public articles live under `docs/content/{en,es,pt,fr,zh,ja}/`, separated
into user and developer audiences. Read current source before updating a
guide, especially when an old design contains future requirements. Update
all six equivalent paths in the same change with complete localized prose.

Each public article needs exactly one H1, a clear goal and prerequisites,
concrete steps or examples, an expected result, failure recovery and an honest
feature status. Preserve stable `docId` and `translationKey` values. Metadata
includes localized `title`, `locale`, `audience`, `featureStatus`,
`contentStatus: reviewed`, `sourceLocale: en` and numeric `order`.
`featureStatus` is `available`, `experimental`, `planned` or `historical`.

Set `sourceRevision` to the SHA-256 of the English Markdown body and
`translationRevision` to the SHA-256 of that article's own localized body,
after removing frontmatter and trimming outer whitespace. Review source and
translations before recording revisions with
`bun docs/scripts/record-review.ts developer/example.md` (the path after the
locale directory). It updates the six equivalents only when explicitly run.
Hashes detect body drift; they do not prove semantic equivalence or identify
a human reviewer. Compare commands, RPC names, environment variables, payload
keys, limits and negations in technical review. CJK prose is counted with word
segmentation instead of whitespace. A copied English article is not a translation. Keep UI
labels and API identifiers exact when they name real controls or methods.

```sh
bun scripts/task.ts docs check
bun scripts/task.ts docs test
bun scripts/task.ts docs build
bun scripts/task.ts demo build
TIKTOOLS_SITE_ALLOW_DIRTY=1 bun scripts/task.ts site build
bun scripts/task.ts site preview
```

For a full development loop with working embedded demos use
`bun scripts/task.ts site dev`, which starts docs and demo together; VitePress
proxies `/demo/` to the demo dev server. For separate loops use
`bun scripts/task.ts docs dev` and `bun scripts/task.ts demo dev`. The default combined preview uses
`http://127.0.0.1:4173/TikTools-app/`; the demo is under `demo/`. The dirty-build
flag permits a local review artifact and records its dirty status. It is not
a source revision or publication claim. Keep `TIKTOOLS_SITE_BASE` consistent
across docs, demo and assembly; see
[the demo development guide](docs/content/en/developer/demo.md).

The demo must use fictional fixtures and remain usable without native IPC,
real accounts, production requests or effectful plugin execution. Keep demo
behavior behind its explicit transport/bootstrap boundary. Do not introduce
demo-only business rules into the production core.

`docs/inventory.json` is the migration baseline. Every original document and heading must retain a recorded destination in
`docs/migration-map.json`. Retired Markdown stubs and duplicate images have
been removed from the active tree; use current guides or versioned originals.
Preserve retained reference documents and images byte-for-byte in
`docs/internal/archive/<original-repository-path>`. Obsolete implementation plans,
agent progress logs and dated test reports may be removed from that archive:
record an explicit `archiveRetention` of `git-only`, a reason and an immutable
source-commit URL in the migration map, and record the same retirement in archive
provenance. Keep the baseline inventory and current topic destinations intact.
Historical links from retained originals resolve through that map; do not edit
the original bytes or recreate retired copies. The archive remains outside
public content and search.

The site and release-feed workflows share the exported `reapplyWithCas`
contract in `scripts/publish-site.ts`: fetch the current head on every attempt,
reconstruct only authorized changes, and use a normal fast-forward push. Site
publication requires the manual publish input on `remake` and credentials for
the selected target. The feed writer reauthenticates and selects channels from
current signed heads on every retry; it never restores an old snapshot. GitHub
concurrency groups do not serialize writers running in different repositories.
`RELEASE_REPO` selects the actual target, including when a fork builds for the
canonical repository.

The site publisher verifies the assembled manifest's hashes, source commit and
central base, and rejects dirty production artifacts. Its default mode computes
a plan; `--publish` is the explicit write mode. It preserves `updates/`, CNAME,
`.nojekyll` and all foreign paths. First publication over a legacy site requires
an explicit reviewed ownership seed with hashes matching the current branch;
the publisher refuses to adopt existing files implicitly. A conflict reapplies
the site to the new branch head without restoring any earlier feed snapshot.
The local `TIKTOOLS_SITE_ALLOW_DIRTY` flag never enables production publication.

<span id="security-and-privacy-"></span>

## Security and privacy

Never commit TikTok cookies, session tokens, API keys, private keys, `.env`
files, credentials or generated local databases. Keep session cookies in
memory and omit them from logs, issues, tests and pull requests. Use fake
credentials and isolated profile directories in fixtures.

Preserve caller identity, host capability discovery, scoped grants and native
ownership boundaries. Unknown outcomes require the existing durable receipt
recovery; a new command ID must not silently repeat an effect. Native plugins
and trusted `.node` addons execute in process, and a process boundary is not
an OS sandbox. For frontend changes use `src/web/shared/api/` and shared UI
primitives rather than recreating the retired `src/web/platform` layer.

<span id="releases-and-branch-policy-"></span>

## Releases and branch policy

Release tags are maintainer-controlled. Keep application and packager version
files synchronized through the version task, then verify them against the
staged executable:

```sh
bun scripts/task.ts version check
```

An intentional version change uses `bun scripts/task.ts version bump <version>`;
use the actual reviewed version. Packaging stages the executable, `web/`,
license and README, with separately installed external plugins. Extraction
checks complement real install, upgrade, shutdown and restart tests.

Follow `.github/workflows/release.yml` and the
[release engineering guide](docs/content/en/developer/releases.md):

- Keep historical tags and published assets immutable. Produce and verify
  checksums before exposing a release. New source tags carry the exact
  [web SDK archives](vendor/tiktools-plugin-sdk/README.md) referenced by their
  Bun lockfile; do not substitute archives from a later SDK version.
- For a signed updater feed, sign package bytes and exact manifest bytes
  using protected secrets and embed only the trusted public key. Without the
  configured repository public key, the workflow may publish assets/checksums
  without an updater feed. Native installer signing is separate; plugin
  publisher keys are also distinct from application updater keys.
- Upload to a draft release, download the uploaded assets and verify their
  exact names and hashes, then publish the verified draft.
- Promote signed update channels only after their referenced assets are
  published and verified. Authenticate existing channel heads, enforce SemVer
  ordering and serialize publishers.
- Use bootstrap only for genuinely absent initial channel heads. Preserve a
  valid feed if signing, upload, verification or publication fails.
- Keep experimental installer gates dependent on their platform acceptance.
  Source versions, release notes and queued or failed jobs are not proof that
  a release or website is published.

Repository administrators should protect `remake` with pull requests, required
applicable status checks and an up-to-date branch; keep force pushes and branch
deletion disabled. Preserve other owners' changes and document any checks
that the local environment cannot run.

The [exact original contributor guide](docs/internal/archive/CONTRIBUTING.md)
is retained with its hashes in the [migration map](docs/migration-map.json).
