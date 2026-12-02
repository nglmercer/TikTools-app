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
  - Watch `PluginStatus.enabled`: `false → true` schedules a reload
    after a 2500 ms process-startup grace delay. Enabled state is
    configuration, so this signal is guaranteed live even if `running`
    is never populated; the delay is the honest cost of not having a
    real "process is up" signal.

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

## Phase 2 — authoritative lifecycle push (planned)

Replace the heuristic with real signals:

1. Rust host emits a plugin lifecycle event on the control channel
   (`plugin.started` / `plugin.stopped` with `pluginId` and a generation
   counter) at the points that already log `plugin started/stopped`.
2. Frontend listens (the control client already fan-outs pushes) and
   PluginInlineFrame reloads exactly when its plugin's generation
   changes — no delay guessing, crash recovery included.
3. The enabled-watcher and its timer are deleted.

## Phase 3 — dev-loop file watching (planned)

For dev mode only: the host already re-stages `.dev-plugins` on
`bun run start`; a watcher on the staged `ui/dist` (or a vite build
hook in the plugins repo hitting a control endpoint) triggers the same
generation bump as a restart, making rebuilds appear without any click.
Keep this strictly dev-gated — production plugins are immutable per
install.

## Non-goals

- HMR-style incremental updates inside the frame: the sandboxed iframe
  cannot hold a vite HMR websocket under the plugin CSP
  (`connect-src 'none'`), and the broker is the only channel. Full
  document reload is the correct granularity for plugin UIs.
