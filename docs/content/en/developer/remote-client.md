---
title: "Remote clients and recovery"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: "en"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "e92e3a6aaa7ab8aaf82a2bcc35ecd6ac7707dc504cd69db6f5ba814650247576"
translationRevision: "e92e3a6aaa7ab8aaf82a2bcc35ecd6ac7707dc504cd69db6f5ba814650247576"
order: 90
---

# Remote clients and recovery {#remote-clients-and-recovery}

## Goal and prerequisites {#goal-and-prerequisites}

Drive a host from another device without creating a local LIVE core. Remote control is not compiled into the host or the CLI: it is the installable `tiktools.remote-control` plugin, which owns its WSS relay and reaches the host only through the capability-gated `host.call` channel. You need Cloud sign-in on the host, the plugin installed and enabled, and an owner-approved team invitation (see [collaboration](collaboration.md) for grants and [transports](transports.md) for the other routes).

The earlier `tiktools remote inspect|pair` commands, the `--remote-profile` and `--fingerprint` flags, profile files, the `remote-profiles` SDK feature and the `RecoveryStream` helper no longer exist. `tiktools-desktop --controller` and `--remote-profile` are rejected at startup with a message that points to the plugin.

## Start the plugin gateway {#start-the-plugin-gateway}

The reference implementation is [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote). It is an example, not a packaged plugin: the production package is built from the external plugins repository. Its manifest contributes four actions, and the CLI can run them once the plugin is installed and started:

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` checks the host channel, `start` opens the relay for a paired host and device, `stop` closes it and `status` reports `running` or `stopped`. The same actions are buttons on the plugin's **Remote Control** page. Replace `HOST_ID` and `DEVICE_ID` with the identifiers shown after you enroll the host and the controller.

## How the example authenticates {#how-the-example-authenticates}

The plugin never receives a bearer token, a `ControlApi` handle, cookies or raw settings. It asks the host for two things through `host.call`:

1. `cloud.status` returns the nonsecret Cloud origin.
2. `remote.controller.ticket` returns a short-lived, single-use relay ticket that the host mints with its own Cloud session.

With those it opens `/api/v3/remote/socket`, sends the ticket, waits for a `ready` frame with the `controller` role and then forwards each admitted `command` frame to `remote.command.dispatch`. The host owns expiry, policy revision and identity, so a plugin cannot forge a controller's authorization. Only a closed list of read operations is dispatched (live status, workflow, automation and competition reads, and points info and leaderboard); any other operation is refused. Pairing and grants are managed with `remote.pair.list`, `remote.grant.list` and `remote.grant.revoke`. A relay connection proves transport only, never RPC authority.

## Preserve command identity {#preserve-command-identity}

Read a resource with metadata before a supported mutation. Retain its base revision, host instance and durable command ID. If the connection disappears after submission, query `collaboration.commands.get` with that original ID. A receipt is historical; refresh the resource separately. Workflow disable/delete, points adjustments and disabled author-owned automation drafts have different contracts and grants.

## Expected result and status {#expected-result-and-status}

Remote control is experimental. Starting the relay, completing pairing or holding a ready link does not authorize arbitrary edits: the plugin gets a fresh, narrow, time-limited session per call. Remote automation reads expose closed summaries, never editable source; remote enable/fire and local owner adoption remain separate. The desktop has no controller window or profile-bound journal in this build.

## Recover {#recover}

On a sequence gap, use the negotiated subscription snapshot/resume path and clear private projections when identity changes. Do not replay business mutations automatically after reconnect. If the relay socket closes, the plugin logs the reason and keeps its runtime until you run `stop`; run `stop` and then `start` again, which requests a new ticket. Real multi-PC acceptance must be reported separately from loopback tests.

## Operational details {#operational-details}

Apply a reliable event to the matching snapshot/projection before calling `acknowledge`; acknowledging first loses recovery evidence. On reconnect, resume only with the same host instance, subscription, session and grant context. A gap, changed host/session/grant, rejected cursor or browser gap closure requires fresh authorized snapshots, then a new subscription. Do not replay mutations from event history. Use the [metadata and original-command recipe](control-api.md#operational-details) for uncertain writes.

Local `event` envelopes contain `{topic,data?}`; unit variants can omit data. Remote `event.params` is a ReliableEvent with string sequence, event ID, resource version and actor. `event.gap` is a separate method. Example envelopes below are illustrative, not a durable replay of missing effects.

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## Command line operations {#command-line-operations}

Every operation in this guide is also available from the CLI — offline, scriptable and agent-friendly. Usage lines are parser syntax and stay in English in every locale.

<!--@include: ../../../.generated/cli-domain-web.en.md-->

See the [full command reference](cli.md) for conventions, JSON output and destructive-operation markers.
