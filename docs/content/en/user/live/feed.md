---
title: "Read and inspect the LIVE feed"
docId: "user.live.feed"
translationKey: "user.live.feed"
locale: "en"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "38ebbb3d3772780eaf134a9b1c317faf1c13d117aa55a83c732a4ddab580497c"
translationRevision: "38ebbb3d3772780eaf134a9b1c317faf1c13d117aa55a83c732a4ddab580497c"
order: 20
---

# Read and inspect the LIVE feed {#read-and-inspect-the-live-feed}

## Goal and prerequisites {#goal-and-prerequisites}

Find an event, inspect its fields and distinguish a paused display from a disconnected room. Start with a [LIVE connection](connections.md), or use events already present in the current feed. The feed is a bounded working view, not a complete recording of a broadcast.

## Inspect activity {#inspect-activity}

1. Open **Live feed** and confirm the active creator in the connection status.
2. Choose an event filter: all events, chat, gifts, likes, follows, joins or other social activity. Combine it with search to find an author, message, gift name or exact gift ID.
3. Select **Pause** to stop automatic scrolling while you read. Events can continue arriving and the unread count can increase. This control does not disconnect TikTok or suspend automations.
4. Select an event to open its inspector. Read the event type and available details before choosing automation fields. Not every event carries chat text, gift information or a viewer identity.
5. Select a viewer's name or avatar to inspect their tracked profile. Use the inspector toggle if the details panel is hidden.
6. Select **Resume** or the unread-event jump button to return to incoming activity. Clear the search and select all events when checking whether activity is arriving.

Use the labeled controls with keyboard focus where possible. Pausing scrolling helps when movement makes reading difficult. A missing avatar has an initials fallback; a picture is not needed to identify a viewer.

Chat, emote-chat and gift rows can show **MOD** or **SUB** badges when TikTok reports that author as a moderator or subscriber of the current creator. A row without a badge does not prove the opposite state because the platform can omit an unknown value. Automation filters can inspect `event.user.isModerator` and `event.user.isSubscriber`; a `null` or missing value means unknown, not false.

## Expected result and status {#expected-result-and-status}

Filtering and inspection are available. During heavy traffic, the interface can show a limited rendering window and report dropped UI events. These indicators describe the display; do not use its visible row count as an accounting total. [Analytics](../points/statistics.md) queries persisted aggregates separately.

## Recovery {#recovery}

If the feed is empty, remove filters, resume scrolling and check connection status. A quiet room may be healthy. Reconnecting to the same creator retains context; switching creator changes it. **Clear** empties the working feed and does not reset points or analytics. Investigate loss indicators through [diagnostics](../preferences/troubleshooting.md), without assuming all missing display rows are missing upstream events.

<DemoFrame scenario="feed" locale="en" title="Demo: feed" />

## Operational details {#operational-details}

This version retains up to 300 displayed events and stages up to 900 while presentation waits. Retention evicts the oldest non-gift row first; gifts are evicted only when no other types remain. An older gift can therefore outlast a newer chat. Pausing scrolling does not stop ingestion or guarantee retention. Filters cannot restore evicted rows; a loss warning is evidence of an incomplete view, not permission to replay points or actions.
