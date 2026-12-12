---
title: "Plugin permissions and isolated UI"
docId: "developer.plugins.permissions-ui"
translationKey: "developer.plugins.permissions-ui"
locale: "en"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "962812dbcb57904ef2c9a652cd4f203ef0ae3cb48a467e20a5cb2ab1050edeb5"
translationRevision: "962812dbcb57904ef2c9a652cd4f203ef0ae3cb48a467e20a5cb2ab1050edeb5"
order: 270
---

# Plugin permissions and isolated UI {#plugin-permissions-and-isolated-ui}

## Goal and prerequisites {#goal-and-prerequisites}

Expose configuration and intentional host effects without importing plugin script into the main application. Use a validated manifest, the matching plugin SDK/UI package and a private test host. Read [runtime trust](runtimes.md): a manifest capability is not an OS sandbox for native libraries or process executables.

## Declare a narrow contribution {#declare-a-narrow-contribution}

Describe action fields/settings through manifest JSON schemas and UI hints. Simple declarative pages render trusted host components. `events.publish` gates event intents; host audio additionally requires the `audio.play` capability and `audio.output` permission. Check the canonical [manifest schema](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/f1ef687d26c1a41433be45c270fcdcf1f3952471/packages/plugin-sdk/plugin.schema.json) and Rust parser rather than copying an exhaustive permission list into documentation.

Declarative pages may ship `recipes.css`; the installer compiles those rules with the same utility pipeline and scopes every selector to the page subtree. Nodes are data and have no `class` attribute: give a node a stable `key` and target its rendered `[data-plugin-node="key"]` handle, composing utilities with `@apply`. Because this stylesheet enters the privileged host document, external resource loads and document-global CSS such as `@keyframes`, `@font-face`, `@property` and `@layer` are rejected rather than executed.

Processors require their declared enrichment contribution and return side-effect-free annotations/views/logs. Domain observers require `events.subscribe` and receive a stable envelope through bounded delivery, not the internal Rust event enum or arbitrary transport handles.

## Build an isolated custom page {#build-an-isolated-custom-page}

A manifest `ui` with `apiVersion:1` and `mode:"webview"` points at a confined HTML entry under `ui/`. The `webview-ui` template uses Vue single-file components compiled at install time, without a JavaScript build step. The main application hosts an opaque-origin script-enabled frame; optional pop-out windows use a restricted native broker. Custom script never executes inside the main Vue runtime.

Single-file components may import relative `.js` and `.ts` helpers inside `ui/`. The installer mirrors reachable helpers under `__tiktools/sfc/`, strips TypeScript types with the same compiler, and rewrites static imports, re-exports and dynamic imports. Extensionless files and `index` modules resolve; an explicit `.js` specifier may also name a `.ts` sibling when no `.js` file exists. Only the approved first-party modules `@tiktools/plugin-ui`, `/tour`, `/icons`, `/kit`, `/guides` and `/jsx-runtime` resolve as bare package imports. TypeScript JSX/TSX render code is lowered to Vue runtime calls during installation. Other package imports, asset imports, query/fragment suffixes and files outside `ui/` are outside the no-build contract: a component that references one is skipped with an install warning rather than cached as a broken page.

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
window.addEventListener('pagehide', stop, { once: true });
```

The host supplies plugin identity. The client cannot choose another plugin ID. Broker methods are limited to its own settings/actions/options/events plus locale/theme. A page opened without a broker fails explicitly. Executing an action from a page is a live effect, even if the button says test.

## Expected result and status {#expected-result-and-status}

Declarative rendering, inline frames and native pop-outs have implemented contracts and tests. CORS/CSP, source-window binding and native broker allowlists jointly enforce the boundary; Shadow DOM does not. WebKitGTK's non-configurable IPC property does not need deletion because the native handler itself is restricted.

## Recover and verify {#recover-and-verify}

For a blank frame, inspect asset paths, CSP and opaque-origin CORS before loosening policy. For `broker unavailable`, verify the hosting context. Run `bun scripts/task.ts test bun plugin-ui` and `bun scripts/task.ts test web plugin-webview-host`. The [broker package](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/f1ef687d26c1a41433be45c270fcdcf1f3952471/packages/plugin-ui/src/broker.ts) owns envelope/version behavior and teardown semantics.

## Operational details {#operational-details}

Evidence processors need both `processorTypes` and the `events.enrich` capability; decision processors instead use `stage: "decision"` and the `events.decide` capability. Declarative packages are skipped because they execute no processor code. Enable/install the package and verify processor readiness before testing its event sample. Start from TextIntel’s manifest/SDK `Plugin::enrich`, not a declarative-only manifest. See [the processor operation recipe](../automations.md#operational-details).

Promise-returning broker calls fail without a broker, but `subscribe` on a top-level page returns an empty unsubscribe function and iframe subscription errors are ignored. Check `broker.transport()` plus a call such as `getSettings()`, and report its rejected promise; a subscription is not a connection probe. Verify isolation with the exact command below.

```sh
bun scripts/task.ts test web plugin-webview-host
```

```ts
const broker = createBrokerClient();
console.log(broker.transport());
await broker.getSettings();
```

```json
{"capabilities":["events.enrich"],"processorTypes":[{"id":"acme.analyze","title":{"default":"Analyze"},"eventTypes":["tiktok.chat"],"stage":"evidence","timeoutMs":250,"failureMode":"pass-through","inputs":[{"path":"event.data.comment","role":"message"}]}]}
```
