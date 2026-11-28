---
title: "Install and manage plugins"
docId: "user.plugins.index"
translationKey: "user.plugins.index"
locale: "en"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "1df2c0f55bbf108c633ad923d4d6a07c14b42c079fd62b5a684138a3c415cd98"
translationRevision: "1df2c0f55bbf108c633ad923d4d6a07c14b42c079fd62b5a684138a3c415cd98"
order: 10
---

# Install and manage plugins {#install-and-manage-plugins}

## Goal and prerequisites {#goal-and-prerequisites}

Add an integration, review its requested access and confirm that its actions are usable. You need a desktop package compatible with the plugin's operating system, architecture and host version. Remote catalog and download operations require network access; some account-based services also require [Cloud sign-in](../cloud/account.md).

## Review before enabling {#review-before-enabling}

1. Open **Plugins** and inspect Installed, Explore or Updates. Explore requests plugin entries only. Find automation templates and profiles in [Automations](../automations/templates.md).
2. Select a plugin to inspect its description, version, compatibility and runtime. Check the publisher and requested capabilities or permissions rather than trusting a familiar display name alone.
3. Use the install flow to inspect the package preview. Review the exact version, signature information, requested access and changes from an installed version before confirming installation.
4. Wait for the package job result. Downloading, installing and enabling are distinct stages; a catalog card alone does not mean the runtime is ready.
5. Open the plugin's Settings or Connection pane. Supply its service address and credentials only in the intended fields. Use a declared connection check when offered.
6. Enable the plugin, then check whether its action types or pages appear. Create a narrowly scoped [logging rule](../automations/first-rule.md) before attaching a powerful external action.

Plugins can run native code or separate processes. A process boundary can isolate a crash, but it is not an operating system sandbox. Install software from publishers you trust. A valid signature identifies reviewed package provenance; it does not make every effect appropriate for your workflow.

## Choose how plugins update {#choose-how-plugins-update}

Update behavior has two levels. For every plugin, open **Plugins**, then the catalog's tools menu, then **Preferences**:

- **Channel** selects **Stable** or **Beta** releases.
- **Automatic updates** is one of **Never check**, **Notify me**, **Install fixes automatically** or **Install fixes and features automatically**.
- **Check every** sets the interval, from 1 to 168 hours.
- **Allow local package installation** permits installing a `.plugin` file from disk.

To override the defaults for one plugin installed from a registry, open its details, go to **Versions** and change its own channel and automatic-update setting, or select **Keep this version (pin)** to stop it moving. The same controls exist as `tiktools plugin policy`, `plugin pin` and `plugin unpin`. An update that needs new permissions or a new major version always waits for your review, whatever the setting.

## Server connections and Cloud webhooks {#server-connections-and-cloud-webhooks}

Plugins that talk to an outside service keep that service's address and credentials in the **Server connections** panel of **Connections**. Select a server to edit its settings and run its connection test.

When the host announces Cloud integrations, a **Webhooks** area appears beside **Servers**. It lets an outside service send events to your account:

1. Type a connection name of 1 to 120 characters and select **Create webhook**.
2. Copy the delivery address and the signing secret now. The secret is shown once, so use **Copy secret** and store it where the outside service keeps its signing secrets, then select **Done**.
3. Each connection shows whether it is **Active** or **Revoked**. **Events** lists the recent deliveries it received, and **Disconnect** (followed by **Confirm disconnect**) revokes it.

Webhooks need a [Cloud sign-in](../cloud/account.md) and are separate from plugin server settings and from your TikTok connection.

## Plugins you may find {#plugins-you-may-find}

These optional plugins are published in the separate plugins repository. What Explore actually offers depends on the registry you use, so check the version and requested access first.

| Plugin | What it does | Setup notes |
| --- | --- | --- |
| Hotkeys (`hotkeys`) | Publishes global shortcut and key-sequence events (`hotkey.pressed`) that automations can trigger on, and reports listener health as `hotkey.status`. | Desktop only. It uses a native addon, so review its trust level before enabling. |
| Minecraft Server (`minecraft.server`) | Drives a local Minecraft server through the CommandAPI mod: give items, spawn mobs, apply effects, change weather, send messages and run commands. | Set the **Server URL**; its port changes on every Minecraft start unless you pin it in game. There is no connection probe, so use an action test. |
| PEAK Game (`peak.game`) | Controls PEAK through its local PEAKapi: spawn items, entities and hazards, and clear what the API created. | Start PEAK with BepInEx and PEAKapi once, then use **Connect automatically** on its connection page to import the token. |
| R.E.P.O. Game (`repo.game`) | Controls R.E.P.O. through its local REST API: spawn enemies, items, valuables and upgrades, heal or revive a player, and clear API-spawned enemies. | Start R.E.P.O. with REPOapi once, then use **Connect automatically** on its connection page. |
| Sonora (`sonora`) | Controls a running Sonora music player: search and play, search and queue, play, pause, next and previous track. | Leave the socket path empty to use the default control socket of the player. |
| Text Intelligence (`textintel`) | A pre-filter processor that analyzes chat comments and viewer names with a local engine before automation filters run. Annotations appear under `event.intel` and raw fields are never changed. | Choose what to analyze in its settings. If analysis fails, the original event passes through unchanged. |

## Expected result and status {#expected-result-and-status}

Package review, installation jobs, plugin preferences and version management are available. Actual actions depend on the installed manifest, host capabilities and external service. Event processors have their own panel and can add optional analysis fields to events; raw fields remain distinct.

## Recovery {#recovery}

For installation failure, read the job error for compatibility, signature, runtime or download problems. Do not weaken verification just to clear an error. If an update causes trouble, inspect retained versions and use rollback where available. Review dependent automations before disabling or uninstalling a plugin. Keep [backups](../preferences/backups.md) of plugin data and configuration before removing them.

<TourFrame id="plugin" locale="en" title="Demo: plugins" />

## Command line operations {#command-line-operations}

Every operation in this guide is also available from the CLI — offline, scriptable and agent-friendly. Usage lines are parser syntax and stay in English in every locale.

<!--@include: ../../../../.generated/cli-domain-plugin.en.md-->

<!--@include: ../../../../.generated/cli-domain-registry.en.md-->

<!--@include: ../../../../.generated/cli-domain-processor.en.md-->

See the [full command reference](../../developer/cli.md) for conventions, JSON output and destructive-operation markers.

<TourFrame id="pluginSetup" locale="en" title="Guided tour: Configure a plugin" />
