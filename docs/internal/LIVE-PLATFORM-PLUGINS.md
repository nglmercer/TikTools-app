# Live platform plugins

TikTools treats live platforms as plugin-owned transports, not as built-in providers. A provider plugin owns only:

- transport, authentication, reconnect and rate-limit behavior;
- provider parsing and validation of provider-specific wire data;
- mapping into the versioned `tiktools-live` ingestion contract;
- provider-specific configuration UI in its own plugin page.

The host remains authoritative for everything that can affect users or money-like counters:

- the `live.ingest` capability and reserved `live.*` namespace;
- ingestion schema/session/payload validation and bounded deduplication;
- platform, session, connection, timestamp, identity and authority stamping;
- feed projection, automation dispatch, points, persistence and analytics;
- compatibility from native `tiktok.*` events into generic `live.*` triggers.

A plugin must never write points, feed rows, analytics or `live.*` automation events directly. It emits `platform.live.ingest` batches. If the manifest does not declare both `events.publish` and `live.ingest`, the host drops the batch.

## Ingestion contract

The shared crate `crates/tiktools-live` is the contract and template for new providers. Batches use `schemaVersion: 1` and up to 96 messages, but plugins should also account for the host plugin-event byte limit; the Twitch reference uses batches of 32 IRC-derived messages.

Message kinds:

- `session_start`: declares a plugin-scoped stream, channel and supported capabilities.
- `session_state`: reports reconnecting/error state with bounded retry metadata.
- `session_end`: ends the stream, optionally with a structured provider error.
- `gap`: explicitly reports lost provider events.
- `event`: carries one canonical `LiveEventInput`.

Canonical payload kinds are `chat`, `follow`, `subscription`, `gift`, `like`, `share`, `join`, `room_stats`, `connected` and `disconnected`. Provider-specific metadata belongs in `extensions` under a provider key; monetary amounts keep their original decimal string and `unit` (for example `twitch_bits`) and are never coerced into TikTok diamonds.

Provider user IDs must be stable provider IDs, not display names or lossy JavaScript numbers. The host derives collision-resistant platform-qualified keys.

## Minimal manifest shape

```json
{
  "id": "example.platform",
  "runtime": "process",
  "entry": "example-platform-plugin",
  "capabilities": ["events.publish", "live.ingest"],
  "eventTypes": [
    { "type": "platform.live.ingest", "title": { "default": "Live ingestion" } }
  ],
  "ui": {
    "apiVersion": 1,
    "mode": "declarative",
    "pages": [{ "id": "main", "title": { "default": "Example Platform" }, "body": { "type": "stack", "children": [] } }]
  }
}
```

The page is surfaced as a normal plugin tab by the existing shell navigation. Connection controls should be plugin actions (`connect`, `disconnect`, `status`); secrets belong in the plugin settings schema with `"secret": true` or in action fields and must never appear in emitted events or logs.

## Runtime status surface

A live-platform `status` action should return a small structured result in addition to its human summary:

```json
{
  "phase": "stopped|connecting|connected|reconnecting|failed",
  "workerRunning": false,
  "channel": "example",
  "message": "Connected to #example",
  "error": { "code": "transport", "message": "..." },
  "reconnectAttempt": 0,
  "retryAfterMs": null,
  "updatedAt": 0
}
```

Declarative pages render that result with the generic `action-status` node. The node owner-scopes and polls one declared plugin action (1–60 seconds); it is not a platform-specific UI node. `stateKey` may publish the phase to page-local state, and buttons may use `disabledWhen` against that local value so incompatible lifecycle actions are disabled without expressions or plugin-supplied markup:

```json
{
  "type": "action-status",
  "action": { "type": "plugin-action", "actionType": "example.platform.status" },
  "pollMs": 2000,
  "stateKey": "connectionPhase"
}
```

CLI action calls remain dry-run unless `--live` is passed. Use `target/debug/tiktools --json plugin action example.platform.status --live` when verifying real runtime state.

## Twitch reference implementation

`examples/plugin-twitch` is the reference provider. It demonstrates:

- anonymous read-only Twitch IRC over TLS WebSocket;
- reconnect handling;
- bounded IRC parsing;
- mapping `PRIVMSG` to `live.chat`;
- mapping subscription `USERNOTICE` messages to `live.subscription`;
- mapping Bits cheers to `live.gift` with `unit: "twitch_bits"` and no diamond conversion;
- bounded local queues, explicit gaps and batched host ingestion.

Build it independently because installable examples are intentionally outside the app workspace:

```sh
cd examples/plugin-twitch
cargo test
```

From the TikTools repository root, build and pack the current platform through the devkit, then install the printed archive through the normal CLI path:

```sh
cargo run -p tiktools-plugin-devkit --bin tiktools-plugin --locked -- \
  build examples/plugin-twitch --release --out-dir dist/plugins
target/debug/tiktools --json system info  # exit 0: host is running; exit 3: no IPC host
target/debug/tiktools plugin install dist/plugins/tiktools.twitch-0.1.0-linux-x64-gnu.plugin --replace
```

Do not copy `plugin.json` and the executable manually; the installer owns validation, staging, replacement and the running-host refresh. Configure `channel` in the plugin settings or the connect action. No OAuth token is needed because the reference intentionally uses Twitch's historical anonymous read-only IRC login. That behavior is legacy/undocumented and can change without notice; production providers should migrate to authenticated IRC with a user token scoped `chat:read` or to Twitch's recommended EventSub/API path.

## TikTok exact-transport migration gaps

The builtin `tiktools.tiktok` connector is intentionally **not** a pure
`platform.live.ingest` provider yet. It preserves the exact native TikTok
pipeline through typed connector actions because schema version 1 and the
current host control plane are still lossy. This inventory is the migration
contract for a future pure-ingestion connector; treat every item as a blocker
unless the feature is explicitly accepted as provider-specific rather than
canonical.

### Canonical event and identity fidelity

- **Canonical payload coverage is narrow.** `LivePayload` covers chat, follow,
  subscription, gift, like, share, join, room stats and connected/disconnected.
  The exact TikTok pipeline also carries emote chat, questions, envelopes,
  control/stream lifecycle details, room pins/notices/banners, goals,
  link-mic/guest/battle events, ranks, polls, commerce/system notices and
  unknown/wire-preserved events.
  **Solution:** schema v2 needs tiered payloads: common canonical kinds plus
  versioned provider facets or provider-specific event kinds. Unknown data may
  be retained only in bounded structural form; it must not become unbounded
  raw protobuf in the trusted host path.
- **Subscription naming is inconsistent.** `canonical_trigger("tiktok.subscribe")`
  currently maps to `live.subscribe`, while the ingestion payload emits
  `live.subscription`.
  **Solution:** choose one canonical topic, keep a versioned compatibility
  alias during migration, and pin it with trigger/projection tests.
- **Gift semantics are lossy.** Generic gifts keep `id`, `name`, `count`,
  decimal `amount` and `unit`, but not TikTok's `diamondCount`, `repeatCount`,
  `comboCount`, `groupId`, `repeatEnd`, `streakable` or icon/catalog metadata.
  The current projection therefore writes placeholders such as `diamondCount:
  0`, `groupId: ""`, `repeatEnd: true` and `streakable: false`.
  **Solution:** add a versioned gift/monetization facet with unit-aware amount,
  batch/streak identity, finalization flag, catalog metadata and artwork;
  calculations must key by unit instead of assuming diamonds.
- **Chat content is lossy.** Generic chat is plain text only; TikTok chat and
  standalone emote chat can carry emote/image spans.
  **Solution:** model bounded rich-message spans and artwork references in the
  canonical chat payload.
- **Viewer identity is lossy.** `ViewerInput` has id/handle/display name/avatar,
  but not TikTok `secUid`, subscriber/moderator state or future role/badge
  claims. The generic automation projection currently writes `secUid: ""`,
  and subscriber-sensitive points logic cannot observe subscription status.
  **Solution:** separate stable identity from optional provider-attested role
  claims (`subscriber`, `moderator`, badges) with explicit unknown-vs-false
  semantics.
- **Social/member/room statistics are lossy.** Generic follow/share/join and
  room stats drop provider action subtypes, member/follow/share counters,
  popularity/anonymous-viewer data and unknown future action values.
  **Solution:** keep canonical kinds for common behavior and bounded provider
  facets for counters and action evidence.

### Points, rankings, analytics and automation parity

- **Generic gifts and subscriptions do not award points.** Ingestion currently
  awards only chat, follow, like, share and join. This avoids inventing a
  cross-currency conversion, but it is not feature parity.
  **Solution:** add explicit per-platform/unit points policy. Subscriptions
  should update subscriber state; gift scoring must be configured by unit or
  provider facet, never silently coerced to TikTok diamonds.
- **Gift rankings and competitions are not parity-safe.** Existing gift-point,
  ranking and competition logic depends on exact repeat/combo/streak/finalize
  semantics and diamond values. Placeholder generic gifts cannot drive it
  correctly.
  **Solution:** introduce a currency-aware contribution ledger and adapter
  layer for competition sources; define explicitly whether each non-TikTok
  monetary unit scores, and how.
- **Analytics are participation-only for platforms.** `record_platform_activity`
  intentionally records counts but leaves monetary value out of `diamonds`;
  cross-platform units are not represented in legacy daily/hourly totals.
  **Solution:** migrate analytics toward a unit-aware ledger or additional
  currency dimensions rather than mixing incompatible amounts in one total.
- **Existing automations are TikTok-namespaced.** The one-way compatibility
  projection lets generic rules consume some native TikTok events, but TikTok
  rules do not consume other platforms and exact TikTok fields are absent from
  generic envelopes.
  **Solution:** define a migration/dual-emission window, canonicalize common
  triggers deliberately, and keep provider-specific topics for exact fields.
- **Feed presentation is degraded.** Generic projections use empty emotes,
  zero diamonds and non-streakable gift placeholders, so gift grouping,
  combo/finalization display and rich chat cannot match the native pipeline.
  **Solution:** drive feed projection from schema facets instead of fixed
  placeholders.

### Ordering, deduplication, loss and backpressure

- **Reconnect epochs are not equivalent to the native generation fence.**
  Ingestion sessions are keyed by `(plugin, stream)`. Reusing the same stream
  key reuses the existing session/connection identifiers instead of creating a
  new authoritative epoch, while native TikTok ingress is fenced by monotonic
  generations.
  **Solution:** define `session_start` epoch semantics in schema v2, have the
  host issue monotonically increasing connection/session generations, and drop
  or quarantine events from superseded epochs.
- **Deduplication depends on optional provider IDs.** Missing
  `source_event_id` disables replay suppression. TikTok `msg_id` is numeric
  and method-scoped; a single provider-neutral string does not capture that
  namespace by itself.
  **Solution:** require source IDs for high-volume capabilities where the
  platform has them, include provider method/kind in dedup identity, and make
  absent-ID replay behavior explicit.
- **Generic gaps are only counts.** Native loss accounting can attribute lost
  generations/epochs; `gap { lost }` cannot express ranges, causes or data
  classes.
  **Solution:** extend gaps with stream/epoch/range/reason metadata and map
  them into the same durability/loss accounting used by the exact pipeline.
- **Provider timestamps are evidence, not ordering authority.** A provider can
  supply an old `occurred_at`; batches and concurrent sessions have no canonical
  sequence order.
  **Solution:** make host-issued per-session sequences authoritative, bound
  accepted clock skew, and use provider timestamps only as evidence.
- **Generic ingestion does not use the native staged-ingress/data-class lanes.**
  High-rate chat/likes/joins can reach feed/automation work without the same
  critical-vs-sheddable prioritization. Batch size alone is not a backpressure
  design.
  **Solution:** add data-class declarations, bounded per-session queues,
  shedding policy and priority lanes to ingestion.
- **The generic plugin poll path is too slow for TikTok-scale traffic.** The
  normal poll is about one second and 16 events per response; batching helps,
  but likes/joins can still overwhelm it. The builtin connector therefore uses
  custom `drainEvents`.
  **Solution:** standardize a streaming/push or high-volume drain protocol with
  sequence acknowledgements instead of a TikTok-only action.
- **Connector queue overflow attribution is coarse.** The connector emits
  `TransportGap` instead of dropping silently, but some overflow gaps cannot
  name exact lost generations.
  **Solution:** carry per-sequence/per-generation ranges through the connector
  queue and the future ingestion gap schema.

### Control plane, discovery, authentication and UI

- **Ingestion is one-way.** Capabilities mention discovery, send-chat and
  moderation, but schema version 1 has no standard host-to-provider control
  operations. Providers invent their own connect/disconnect/status actions;
  TikTok additionally needs cookie/session handling, room discovery,
  `creatorRoom` and random live selection.
  **Solution:** specify versioned control capability contracts and standard
  action/result shapes, including asynchronous jobs for slow connect/discovery
  operations.
- **There is no agnostic Connections surface yet.** `live_platforms` stores
  ingestion sessions, but the main Connections page remains TikTok-centric.
  Twitch already proves provider-owned plugin tabs, not a unified multi-provider
  connection shell.
  **Solution:** build a provider registry from installed `live.ingest`
  manifests, expose standard status/control metadata, and render provider or
  session tabs in Connections.
- **Multi-session user semantics are undefined.** The service caps sessions
  internally, but the primary connection state, feed selection, monitor UX and
  some user-facing flows still assume one TikTok connection.
  **Solution:** define simultaneous-stream policy, per-session routing and
  selection, and per-creator isolation before exposing multiple providers as
  equals.
- **Authentication is provider-specific.** There is no shared OAuth/token
  lifecycle, renewal, revocation or probe contract for live platforms.
  **Solution:** use manifest secret fields plus standard auth status/actions;
  never transmit secrets in events, extensions, logs or summaries.
- **Channel authenticity is provider-claimed.** The host platform-prefixes and
  validates the shape of channel IDs, but does not verify that the underlying
  provider room/creator is the intended one. The native TikTok path performs
  provider-specific discovery/connect validation.
  **Solution:** add a discovery/verification contract, stable platform-native
  room IDs and explicit user confirmation for channel binding.
- **Monitor/reconnect behavior is not generic.** Providers own reconnects, but
  the host's monitor/autoconnect UX and TikTok reconnect semantics are not yet
  represented as provider-neutral session policy.
  **Solution:** project standard retry state and policy capabilities into the
  future Connections shell while leaving transport retry ownership in plugins.

### Process-plugin and builtin-provider limitations

- **Connector actions serialize inside one process worker.** A long connect or
  random-pick operation can serialize other connector actions because process
  plugin actions are synchronous at the worker boundary.
  **Solution:** add asynchronous action/job support to the process protocol or
  a connector-internal command queue with nonblocking status/cancellation.
- **Crash detection can lag worker replacement.** A crash is explicit, but in
  debug builds the host may observe stale status until the replacement worker
  cold-starts.
  **Solution:** add worker heartbeats/watchdog fences and publish a host-owned
  disconnected/degraded state as soon as the worker disappears.
- **The builtin registry is a compile-time catalog.** Integrated providers are
  now registered through one shared `IntegratedProcessProvider` catalog, but
  shipping a new builtin still means changing the host distribution; it is not
  a hot-pluggable signed provider bundle registry.
  **Solution:** package signed builtin manifests/binaries as discoverable
  resources with versioned update and precedence rules, while keeping user
  packages unable to impersonate trusted builtin ids.
- **TikTok still uses a custom exact-RPC plane.** That preserves fidelity but
  leaves two live control/ingestion architectures in the host.
  **Solution:** once schema v2 covers the items above, make the TikTok connector
  emit pure ingestion through an exact-fidelity adapter and retire the special
  host client/control plane.
- **Shape validation cannot prove semantic truth.** `live.ingest` validates
  bounds and ownership, but a malicious or buggy provider can still claim
  plausible events that affect points/automation. Process plugins are trusted
  executable code; the capability declaration is not cryptographic proof of
  provider data.
  **Solution:** require an explicit trust/grant tier for ingestion providers,
  prefer signed first-party providers for money-like events, display the risk
  clearly, and use stronger sandbox/attestation boundaries (WASI when mature)
  where possible.

## Provider implementation checklist

1. Depend on `tiktools-live` and emit exactly its versioned batch shape.
2. Declare `events.publish`, `live.ingest` and `platform.live.ingest`.
3. Keep provider IDs stable and input bounded before sending.
4. Declare truthful capabilities in `session_start`; the host rejects events outside them.
5. Use provider source IDs whenever available so host deduplication can suppress reconnect replays.
6. Never invent unsupported event types or convert monetary units.
7. Queue locally with a hard bound and emit `gap` instead of growing memory.
8. Own reconnects in the plugin; report state instead of silently hiding interruptions.
9. Keep secrets out of events, extensions, logs and summaries.
10. Test malformed input, replayed source IDs, reconnects and batch boundaries before publishing the plugin.
