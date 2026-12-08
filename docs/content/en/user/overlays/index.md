---
title: "Prepare overlays for OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: "en"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "c2608142bd2ac49f50365f49d3582e49c24894023d05486cd43a3b6972094dfc"
translationRevision: "c2608142bd2ac49f50365f49d3582e49c24894023d05486cd43a3b6972094dfc"
order: 10
---

# Prepare overlays for OBS {#prepare-overlays-for-obs}

## Goal and prerequisites {#goal-and-prerequisites}

Design a readable widget, inspect its preview, and connect its browser source to OBS. You need TikTools running, the overlay gateway capability and OBS on the same computer for the default loopback address. Live output also needs the relevant incoming event or configured ranking source.

<DocCallout title="Preview the design first" tone="tip">

Use the sample editor to learn the controls before configuring a broadcast. Its fictional preview helps assess appearance; it does not establish real LIVE delivery or OBS reception.

</DocCallout>

## Design and preview {#design-and-preview}

<DocSteps>

1. **Choose a widget document.** Open **Overlays**, read the gateway status and pick a document, or create one from a starter template (follow, gift, chat, share, subscribe, likes, ranking or reveal).
2. **Make it readable.** Edit the template — HTML with Tailwind classes and values such as `{{name}}` or `{{count}}` (the insert-value chips help) — and the behavior options (visible time, limits or ranking). Check contrast and text size at your actual broadcast resolution.
3. **Inspect the preview and save.** The preview replays sample events with the real renderer. **Save** validates and compiles the template; problems are listed in the panel. Switching documents with unsaved changes asks you to discard them.

</DocSteps>

<DemoFrame scenario="overlays" locale="en" panel="overlays" title="Try the overlay design controls" />

<DocSteps>

1. **Copy the source.** In the preview/source panel, use the copy control to obtain the usable source URL. The displayed URL masks its credential; keep the copied URL private.
2. **Add it to OBS.** Create an OBS Browser Source and paste the copied URL. Keep TikTools running and validate one relevant event before relying on it during a broadcast.

</DocSteps>

The default gateway is `127.0.0.1:17452`. A loopback URL refers to the computer running the browser source, so copying it to another computer does not reach this host automatically. Ranking widgets also need a selected ranking ID; see [ranking status](../points/rankings.md).

## Back up to the Cloud {#use-the-cloud-library}

Editing always happens locally. The editor's **Back up to cloud** button stores a copy of the document source (title, behavior and template) as a new cloud revision. The cloud never edits or runs templates; it only keeps backups you can restore on another computer from the cloud library.

Restoring a backup (from **My overlays** in the cloud library, directly or through a package) creates a new local document with the same content. The host validates the template again on restore, so a backup that no longer compiles is reported instead of silently breaking.

- **Images** uploads one PNG, JPG or WebP file of 1 byte to 512 KiB and reports the new image ID with its size. In the editor, an **Add image** element takes that ID, and **Use last uploaded image** fills it in for you.
- **Package check** takes a package ID and **Check** lists each plugin, template, profile or overlay in it as Ready, Missing, Not installable, Changed since it was packaged or No active registry. Checking applies nothing. If it reports that the package can be applied on this PC, **Apply package** runs it step by step; **Stop after this step** halts it and **Apply progress** shows each step as Waiting, Running, Done, Failed, Skipped or Interrupted. After an interruption, check before retrying, then use **Clear this record** to remove the log.
- **Back up copies** only the document source. Images inside templates are dynamic event images (gift artwork and avatars), so there is nothing else to upload.

## Expected result and status {#expected-result-and-status}

Local widget documents, gateway controls and capability-gated Cloud backups are available. Validate the widget in OBS and confirm real LIVE output on the intended operating system.

## Recovery {#recovery}

For missing output, check gateway state, credentials, source URL and selected document. If the preview is blank, save the document again so the host recompiles it. Report gateway errors through [diagnostics](../preferences/troubleshooting.md).

<DocCallout title="The source URL contains a credential" tone="warning">

Never publish its token in screenshots or support requests. Use the widget-scoped credential from the generated source URL, and verify reception with a harmless event on the intended OBS source.

</DocCallout>

## Operational details {#operational-details}

Install the separate Event Gateway plugin, enable it and confirm it is running before adding live OBS sources. Widget status guides recovery: missing → install; disabled → enable/check availability; stopped → start; credentialUnavailable → restart the gateway once; assetsMissing → repair/rebuild its packaged widget assets; starting → retry briefly; unreachable → inspect loopback port/service. A ready status or local preview proves neither a real LIVE event nor OBS reception.

<TourFrame id="overlay" locale="en" title="Guided tour: Overlays" />

<TourFrame id="overlayObs" locale="en" title="Guided tour: Overlay to OBS" />
