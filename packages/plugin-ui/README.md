# @tiktools/plugin-ui

Broker client for TikTools plugin pages that use `"ui": { "mode": "webview" }`.
A plugin UI never talks to the main TikTools window. It reaches the host only
through this broker:

- in the desktop app the host injects `window.tiktools` into the isolated
  plugin WebView, and the broker calls it directly;
- in a development or sandboxed iframe the broker uses a versioned
  `postMessage` envelope that the parent shim answers;
- on a top-level page with no host every call fails with
  `native plugin broker is unavailable` instead of messaging the page itself.

That error applies to promise-returning calls. `subscribe` without a native
broker on a top-level page returns an empty unsubscribe function; iframe
subscription errors are also ignored. Check `broker.transport()` and a
promise-returning operation such as `getSettings()` before claiming a working
connection. A subscription or its cleanup function is not a connectivity test.

Plugin identity is always supplied by the host; the UI never sends a plugin id.

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
await broker.setSettings({ ...settings, serverUrl: 'http://127.0.0.1:8080' });
const outcome = await broker.executeAction('acme.tts.speak', { text: 'hello' });
const { options, selected } = await broker.getOptions('acme.tts.speak:voice');
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
```

| Method | Host operation |
| --- | --- |
| `getSettings()` / `setSettings(values)` | `settings.get` / `settings.set` for this plugin |
| `executeAction(action, config)` | `actions.execute`, restricted to this plugin's own actions |
| `getOptions(source, refresh?, context?)` | `options.get`, restricted to this plugin's option sources; `context` feeds `optionSources.*.params` templates (bounded scalars) |
| `subscribe(event, listener)` | `events.subscribe` / `events.unsubscribe` |
| `pickMedia(options?)` | `media.pick`, the host-native file/directory picker; resolves with the user-selected reference or `null` when cancelled |
| `getLocale()` / `getTheme()` | `host.locale` / `host.theme` |
| `watchLocale(listener)` / `watchTheme(listener)` | one-shot `host.locale`/`host.theme` plus a subscription to the same-named change topic; the listener fires with the current value first and again on every host change until the returned unsubscribe runs |

The `host.locale` and `host.theme` event topics are host-emitted: they never
travel the control channel. The desktop shim synthesizes them from the
frontend locale store and the document theme attribute, so an inline plugin
frame follows language switches live. Separate plugin windows receive the
initial value only until the native broker learns host state propagation.

`BROKER_API_VERSION` is `1`. Envelopes with another version are ignored, so a
UI built against a newer broker fails closed on an older host.

## Declarative webview UI kit

`@tiktools/plugin-ui/kit` renders a complete plugin settings UI from serializable
node data inside the isolated webview. It is the iframe-side counterpart of the
host-rendered declarative manifest contract: use the host manifest mode when a
page can be represented by the canonical v1 nodes, and use this kit when the
plugin needs tabs, native modals or richer webview-only composition while
remaining sandboxed.

```ts
import { renderPluginUi } from '@tiktools/plugin-ui/kit';

const view = renderPluginUi(app, {
  nodes: [
    {
      type: 'tabs',
      key: 'tab',
      hash: true,
      tabs: [
        {
          id: 'general',
          label: 'General',
          children: [
            { type: 'input', key: 'server-url', bind: 'settings.serverUrl', label: 'Server URL' },
            { type: 'select', key: 'voice', bind: 'settings.voice', label: 'Voice', options: [
              { value: 'standard', label: 'Standard' },
              { value: 'quality', label: 'Quality' },
            ] },
            { type: 'button', key: 'save', title: 'Save', action: { type: 'save-settings' } },
          ],
        },
      ],
    },
    {
      type: 'modal',
      key: 'guide-modal',
      title: 'Advanced',
      children: [
        { type: 'input', key: 'modal-token', bind: 'settings.token', label: 'Token' },
        { type: 'button', key: 'close-modal', title: 'Close', action: { type: 'close-modal', target: 'guide-modal' } },
      ],
    },
  ],
}, {
  settings,
  saveSettings: (values) => broker.setSettings(values),
  executeAction: (action, config) => broker.executeAction(action, config),
});
```

The kit owns tabs/hash routing, modal dialogs, stable key-based ids, settings
bindings and action dispatch. Rendering injects the Rust-generated utility
stylesheet once into the plugin document; callers no longer import component
CSS. `kit.css` remains only as an empty compatibility entrypoint for older
plugin templates. Supported nodes include headings, text/status,
cards/stacks, input/textarea/select/checkbox/range, buttons, tabs and modals.
Supported button actions are `save-settings`, `execute-action`, `open-modal`,
`close-modal`, `start-tour` and `emit`. The handle exposes `showTab`,
`openModal`, `closeModal`, `setText`, `updateSettings` and `destroy`, which is
also the contract tour `prepare` hooks should use.

`@tiktools/plugin-ui/guides` completes the replacement for iframe-owned plugin
guides: `registerPluginGuide` announces catalog metadata through the broker,
re-announces on host locale changes, starts the local sandboxed tour when the
host catalog requests its id, and owns cleanup. Guide execution still uses
`@tiktools/plugin-ui/tour` inside the plugin document.

## Sandboxed tours and utility CSS

`@tiktools/plugin-ui/tour` is the dependency-free, driver.js-style guide engine
for webview plugins. It runs inside the plugin document because the host's
driver.js instance cannot cross the sandboxed iframe boundary. `startTour`
shares the same generated utility stylesheet as the kit and injects it once per
document when needed; no network or host access is required, so the strict
plugin CSP remains unchanged.

The engine supports the guide patterns a plugin settings UI normally needs:

- async tabs and conditionally rendered panels through `prepare`, `waitFor` and
  per-step `timeoutMs`;
- hash redirection through `navigate` (full-page redirects reload the document,
  so the application must resume the tour itself after them);
- forward/backward navigation; `prepare` receives `direction` and must be
  idempotent so Back can restore the previous tab/editor/modal state;
- native modal dialogs: the overlay is hosted inside the open `<dialog>` so
  guide controls remain clickable instead of becoming inert outside the modal;
- click/input/select/checkbox completion requirements through `completion`;
- automatic form demonstrations through `perform`, dispatching real `input` and
  `change` events so framework listeners update;
- keyboard control with ArrowLeft/ArrowRight on non-interactive steps and
  Escape to close;
- placement control, progress display, missing-target policy, lifecycle hooks
  and a `finished` promise through `TourOptions`/`TourHandle`.

```ts
import { startTour } from '@tiktools/plugin-ui/tour';

startTour(
  [
    {
      selector: '#server-url',
      title: 'Server URL',
      body: 'The guide fills this once as a demonstration.',
      navigate: '#general',
      prepare: () => showTab('general'),
      perform: { type: 'input', value: 'http://127.0.0.1:8080' },
    },
    {
      selector: '#voice',
      title: 'Voice',
      body: 'Choose Quality to continue.',
      completion: { type: 'select', value: 'quality' },
    },
    {
      selector: '#modal-token',
      title: 'Token',
      body: 'Type demo-token inside the modal.',
      prepare: () => openModal(),
      completion: { type: 'input', value: 'demo-token' },
    },
  ],
  { next: 'Next', back: 'Back', done: 'Done', skip: 'Skip' },
);
```

The devkit `webview-ui` template includes a complete local testbed covering
hash redirection, tabs, a native modal, input/select/checkbox completion,
automatic input/select demonstrations, keyboard controls and backward state
restoration. Run `bun scripts/task.ts plugin-tour-testbed` and open the printed
local URL to exercise it in a sandboxed iframe with a minimal broker host;
`--build` writes the static harness without starting the server and `--port=N`
selects the port.

The stylesheet is compiled in Rust from static class candidates. In TypeScript
modules, declare utility strings in constants whose names end in `_CLASSES`;
in Vue/HTML templates, static `class` attributes and static string literals in
`:class`/`v-bind:class` bindings are scanned. Run
`bun scripts/task.ts utility-css` after changing those classes and
`bun scripts/task.ts utility-css:check` to verify the generated artifacts.
