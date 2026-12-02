# Plugin webview hot-reload — plan and implementation status

Status: phase 1 implemented (uncommitted), phases 2-3 planned.
Context: inline plugin frames are sandboxed iframes whose document loads
once and never navigates; the broker handshake inside the frame is
negotiated at document load against the plugin process generation alive
at that moment.

## Problem analysis

Two distinct failure modes were conflated as "hot reload does not work":

1. **Dev UI rebuilds are invisible.** `frameSrc` is a static URL per
   plugin+page and the iframe key never changes, so a rebuilt
   `plugins/*/ui/dist` never reaches the open frame. The asset server
   serves files per request, so any reload fetches fresh assets — the
   missing piece is purely a reload trigger.
2. **Plugin restarts leave a dead frame.** Disable/enable, crash
   recovery or `plugins.restart` replace the plugin process. The frame's
   broker transport still points at the dead generation: actions fail
   until the document is reloaded and the handshake re-negotiated.
   Navigating away and back remounted the frame by accident (`v-if`),
   which is why "trying several times" appeared to work.

## Implemented (uncommitted, working tree)

- **Manual reload control** (committed earlier in `cab324a2`): the page
  exposes the same reload affordance popout windows already had,
  remounting the frame through its key. Covers dev iteration.
- **Auto-reload on lifecycle transitions** (this phase, uncommitted) in
  `src/web/pages/plugin-page/ui/PluginPage.vue`:
  - Watch `PluginStatus.running` in the behavior projection: a
    `false → true` transition reloads the frame. Covers restarts and
    crash recovery *when the runtime flag is populated*.
  - Watch `PluginStatus.enabled`: `false → true` starts a 500 ms
    readiness poll — the frame reloads the moment `running` reports
    true, with a 15 s bailout so a failed start still surfaces a fresh
    handshake error. No fixed startup-delay guessing remains.

## Known limitations of the current mechanism

- `PluginStatus.running` is optional in the projection contract and its
  population cadence is unverified. If the host never populates it, the
  running-watcher is dead code and only the enabled-watcher fires.
  Verify in `crates/` where the snapshot writes `running` before relying
  on it.
- The 2500 ms grace delay is heuristic: slow plugin starts (model
  downloads are async and do not block the broker, so this is usually
  fine) can outlast it. The manual reload remains the fallback.
- Dev UI rebuilds without a plugin restart still require the manual
  button: no file-watching exists anywhere in the chain.

## Phase 2 — authoritative lifecycle push (implemented)

Investigation revealed the pipeline already existed end-to-end:
`DomainEvent::PluginStarted { plugin_id }` publishes on every start path
(enable, direct start, `plugins.restart`'s stop+start), the control
channel fans it out as the `plugin.started` topic, and the frontend
already subscribed to it for behavior refreshes. No Rust changes were
needed. `PluginPage.vue` now subscribes directly and reloads the frame
at the exact moment the process is genuinely up — the readiness polling
was deleted. The behavior-projection `running` watcher stays as cheap
insurance for start paths that might not publish (crash recovery), and
all reload signals coalesce into one remount per second.

## Phase 3 — dev-loop file watching (implemented)

- New `DomainEvent::PluginUiChanged` (topic `plugin.ui-changed`,
  reliable lane) plus control method `plugins.ui-changed` — advisory
  only, no runtime transition, validated against the plugin registry.
- `scripts/lib/dev-control.ts`: minimal newline-delimited JSON-RPC
  client for the control socket (the protocol is NDJSON; verified live
  against a running host). Never throws on an absent host.
- `scripts/lib/dev-ui-watch.ts`: chokidar watch over each webview
  plugin's `ui/` tree (excluding dist/node_modules) in the external
  checkout. Changes debounce 400 ms per plugin, rebuilds serialize
  (2-CPU machines), the dist output re-stages into `.dev-plugins`, and
  the host is notified. Editing the vendored `@tiktools/plugin-ui` kit
  rebuilds every webview UI. Rebuilds run the UI-only slice of staging:
  cargo never rebuilds on this path.
- `scripts/start-dev.ts` starts the watcher after staging when a
  plugins checkout is present; `TIKTOOLS_DEV_UI_WATCH=0` opts out.
- `PluginPage.vue` treats `plugin.ui-changed` exactly like
  `plugin.started`: coalesced frame reload.

## Non-goals

- HMR-style incremental updates inside the frame: the sandboxed iframe
  cannot hold a vite HMR websocket under the plugin CSP
  (`connect-src 'none'`), and the broker is the only channel. Full
  document reload is the correct granularity for plugin UIs.
