# Two-workspace sync E2E (agent-driven)

Goal: an agent (or a person) creates its own TikTools workspace on this machine,
signs it in to Cloud, changes data, syncs, and checks that a second workspace
receives the change. Everything below is reachable from the CLI, so no UI is
needed. Both scripts are Bun TypeScript and run on Linux, macOS and Windows.

## Prerequisites

- A built CLI: `cargo build -p tiktools-cli` (override the path with `TT_BIN`).
- A reachable local backend, `http://127.0.0.1:3000` by default (`TT_CLOUD_ORIGIN`).
- Development plugins staged in `.dev-plugins` (`TT_DEV_PLUGINS`), for example by
  `bun scripts/task.ts prepare-plugins`.

## Phases

1. **Isolated workspaces.** `scripts/e2e/two-workspace-sync.ts` starts two headless
   hosts (`tiktools host --ipc`), each with its own `TIKTOOLS_HOME` and
   `TIKTOOLS_IPC_NAME`. The desktop app is not needed: sync lives in the core.

   Rule: every client call needs the same `TIKTOOLS_HOME` and `TIKTOOLS_IPC_NAME`
   as its host, otherwise the client reports `host_unavailable`.

2. **Sign-in per workspace.** `tiktools cloud login` is a browser OAuth flow
   (`cloud.login.begin` → browser → `cloud.login.complete`). For tests,
   `scripts/e2e/login-instance.ts` signs an instance in over HTTP without a
   browser, using an email and password account on the local backend. Without
   `--email` and `--password` it creates a new temporary account.

3. **Change and sync.** Commands the agent can run:
   - Data: `tiktools points`, `globals`, `automation`, `plugin`.
   - Sync and any other method: `tiktools api call <method> [params-json]`
     (`sync.enable`, `sync.now`, `sync.status`), `tiktools api schema <method>`
     to see parameters, `tiktools api discover` to list methods.

4. **Remote control (product path).** Remote control is the installable
   `tiktools.remote-control` plugin, not part of the host binary. An agent that
   wants to help remotely should use that flow (see the developer guide on remote
   clients), not a shortcut.

## Run the full flow

```sh
cargo build -p tiktools-cli
bun run e2e:sync                                   # same as: bun scripts/e2e/two-workspace-sync.ts
bun scripts/e2e/two-workspace-sync.ts --keep       # keep the scratch directory for inspection
bun scripts/e2e/two-workspace-sync.ts --plugin <id>  # plugin selection to change (default audio.play.process)
```

The script creates a temporary account, starts two hosts, signs both in, enables
sync, changes a plugin selection in workspace A, syncs both and reports the
transport and the apply result separately. It stops both hosts on exit and
removes the scratch directory unless `--keep` is given.

## Sign in one instance

```sh
bun scripts/e2e/login-instance.ts --target desktop
bun scripts/e2e/login-instance.ts --target headless --name N --home H --start-host
```

`--target desktop` uses the desktop app's default control IPC; `--target headless`
needs `--name` (IPC name) and `--home` (`TIKTOOLS_HOME`) and can start the host
with `--start-host`. Pass `--email` and `--password` to reuse an account.
