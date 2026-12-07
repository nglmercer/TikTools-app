# Scripts

Every script here is TypeScript (plus a few plain `.mjs` helpers). There are no shell or
PowerShell scripts in this repository except the AppImage linuxdeploy plugin described below.

## Runtimes

- **Bun** runs `scripts/*.ts` (the task runner `task.ts`, packaging, release and site helpers).
- **Node 22.18 or newer** runs the Termux scripts and the Windows PE checker. Node runs
  these files directly with native type stripping, so they need no build step. Termux
  ships Node, not Bun.

Most scripts are not run directly: use `bun scripts/task.ts <task>` (see `bun scripts/task.ts tasks`),
which also exposes the `package.json` scripts `start`, `dev`, `build`, `lint`, `ci` and `test`.

## Top-level scripts

| Script | Runtime | Purpose |
| --- | --- | --- |
| `task.ts` | Bun | Task runner: build, test, lint, CI, site, release and plugin tasks |
| `start-dev.ts` | Bun | Desktop dev loop: allocates a Vite port, then launches the desktop host against it |
| `start-web-dev.ts` | Bun | Headless dev loop: a control host plus the Vite server for browser work |
| `start-packaged.ts` | Bun | Builds `dist/web` and launches the desktop host through the packaged-asset path |
| `sync-web-assets.ts` | Bun | Replaces the `web/` directory a packaged host reads with a fresh copy of `dist/web` |
| `serve-widgets.ts` | Bun | Static loopback server for the built OBS widgets (Playwright and manual checks) |
| `cargo-with-linker.mjs` | Node/Bun | Cargo wrapper that selects the linker and cache (mold, kache) per platform |
| `rust-test-sharded.ts` | Bun | Builds once and runs Rust tests in parallel processes (nextest when available) |
| `lint-custom.ts` | Bun | Project lint rules oxlint cannot express (`<details>` ban, test token and readability rules) |
| `test-literals.ts` | Bun | Read-only report of identifier literals that unit tests repeat |
| `generate-contracts.ts` | Bun | Generates the TypeScript automation event contracts (`bun scripts/task.ts contracts`) |
| `check-universal.mjs` | Node | Verifies the vendored Universal SDK hashes in `src/universal/vendor-lock.json` |
| `check-tiktok-signer-revision.ts` | Bun | Checks that Cargo pins the expected TikTok signer crates and revision |
| `ci-scope.mjs` | Node | Decides which CI gates a change needs from its changed paths |
| `check-version.ts` | Bun | Validates that Cargo, `package.json`, the tag and the binary agree on one version |
| `bump-version.ts` | Bun | Bumps the version across every manifest |
| `release-cut.ts` | Bun | Cuts a release: bump, regenerate docs provenance, verify, commit, push and tag |
| `release-watch.ts` | Bun | Follows a release workflow run with visible phases and timeouts |
| `refresh-docs-releases.ts` | Bun | Refreshes the documentation releases snapshot from the GitHub API |
| `package-release.ts` | Bun | Stages and archives the portable release for one platform |
| `package-installers.ts` | Bun | Packages installers from the already verified staging tree |
| `smoke-appimage.ts` | Bun | Starts an AppImage with disposable data and waits for the real frontend |
| `check-windows-pe.ts` | Bun or Node | Confirms a Windows executable uses the GUI subsystem |
| `generate-update-manifest.ts` | Bun | Signs or verifies the upstream-format update manifest for release assets |
| `stage-update-channels.ts` | Bun | Stages an authenticated stable/beta update-channel snapshot for deployment |
| `assemble-site.ts` | Bun | Assembles `dist/site` (docs, demo and landing) with build provenance |
| `check-site.ts` | Bun | Validates links and assets of the assembled site |
| `preview-site.ts` | Bun | Serves `dist/site` on loopback for preview (`TIKTOOLS_SITE_PORT`) |
| `publish-site.ts` | Bun | Publishes the site and update feeds to the `gh-pages` branch with checked writes |
| `record-intro.ts` | Bun | Records the demo showcase into the intro video, animation and poster |
| `build-plugin.ts` | Bun | Builds and packs a plugin for a target (`.plugin` archive) |
| `dev-plugins.ts` | Bun | Stages development plugins into `.dev-plugins` |
| `sync-plugin-fixtures.ts` | Bun | Syncs `tests/fixtures/plugins` from the external plugins checkout |
| `collaboration-lab.ts` | Bun | Prepares an isolated host for manual two-PC HTTPS/WSS acceptance |
| `profile-live-memory.ts` | Bun | Opt-in process-tree RSS sampler for LIVE memory profiling |
| `run-live-webview-benchmark.ts` | Bun | Runs one isolated Wry/Vue synthetic case and records memory |

## `lib/`

Helpers imported by the scripts above (never run directly).

| Module | Purpose |
| --- | --- |
| `appimage-process.ts` | Starts and owns an AppImage wrapper process and its WebKit descendants |
| `appimage-smoke.ts` | Argument parsing and launch modes for the AppImage smoke test |
| `build-provenance.ts` | Git-derived provenance (commit, dirty state) for docs and demo builds |
| `cli-args.ts` | Strict shared option/flag parsing for script entrypoints |
| `cloud-e2e.ts` | Browserless cloud signup, sign-in and desktop-handoff helpers |
| `dev-launch.ts` | Dev host constants, free-port allocation and readiness waits |
| `dev-orchestrator.ts` | Shared development startup ownership, plugin staging and child-process cleanup |
| `external-plugins.ts` | Locates the optional `plugins-example-tiktools` checkout |
| `fs-artifacts.ts` | Artifact walking, hashing, checked writes and scoped temporary directories |
| `git-tools.ts` | Shared Git revision, dirty-state and GitHub remote helpers |
| `gateway-widgets.ts` | Event Gateway widget kinds, staging and bundle assertions |
| `host-message-contract.ts` | Reads native display keys for tests without duplicating schemas |
| `napi-vm.ts` | Shared napi-vm steps: compile the guest and prepare native addons |
| `plugin-build.ts` | Plugin crate and UI build helpers |
| `plugin-manifest.ts` | Shared plugin manifest validation and typed reads |
| `plugin-id.ts` | The plugin id contract shared with the host and the plugin schema |
| `plugin-targets.ts` | Plugin build target detection and mapping |
| `process-memory.ts` | Cross-platform process-tree memory and activity probing |
| `process-runner.ts` | Child process execution with cancellation and signal forwarding |
| `site-config.ts` | Site base path normalization shared by docs, demo and previews |
| `static-server.ts` | Traversal-safe loopback static artifact server |
| `site-tasks.ts` | Site, docs and demo task definitions |
| `task-registry.ts` | Task registry, including plugin-contributed `cliCommands` tasks |
| `test-runner.ts` | Targeted test selection for `bun run test` |
| `test-shards.ts` | Stable, balanced partitioning of test names into shards |
| `update-channel.ts` | Decides which update feed heads may advance |
| `verify-installers.ts` | Verifies the produced installers and their patched binaries |
| `verify-update-command.ts` | Resolves the command that verifies the update manifest |

## `e2e/`

See [`e2e/README.md`](e2e/README.md).

| Script | Purpose |
| --- | --- |
| `e2e/two-workspace-sync.ts` | Two headless workspaces sign in to a local backend and sync a change (`bun run e2e:sync`) |
| `e2e/login-instance.ts` | Signs a desktop or headless instance in to the local backend without a browser |

## `termux/`

Run with Node from the checkout root.

| Script | Runtime | Purpose | Invoked by |
| --- | --- | --- | --- |
| `termux/check.ts` | Node | Toolchain check and `cargo check -p tiktools-cli` on Termux | `node scripts/termux/check.ts` |
| `termux/doctor.ts` | Node | Environment report and standalone CLI checks | `node scripts/termux/doctor.ts` |
| `termux/test.ts` | Node | Test matrix with an isolated `TIKTOOLS_HOME` | `node scripts/termux/test.ts` |
| `termux/smoke.ts` | Node | Standalone CLI smoke test: IPC, signals, stdio, sandbox | `node scripts/termux/smoke.ts` |
| `termux/common.ts` | Node | Helpers shared by the Termux scripts (not run directly) | imported by the Termux scripts |

`termux/web-smoke.mjs` is a separate JavaScript check for the local web pairing page.

## Other

`appimage/linuxdeploy-plugin-tiktoolswebkit.sh` stays a shell script on purpose: linuxdeploy executes it on Linux packaging hosts only, and `package-installers.ts` copies it into the packager cache. `appimage/gstreamer-plugins.txt` lists the GStreamer plugins bundled into the AppImage.
