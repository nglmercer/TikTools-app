---
title: "Adapt practical automation recipes"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: "en"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
translationRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
order: 30
---

# Adapt practical automation recipes {#adapt-practical-automation-recipes}

## Goal and prerequisites {#goal-and-prerequisites}

Turn a working [logging rule](first-rule.md) into narrowly matched reactions. You need an active profile and observed event fields. Begin with `core.log` actions; replace them with another effect only after confirming matching and frequency.

## Match a chat command {#match-a-chat-command}

The host parses bot-style commands for you. When a comment starts with one of `!` `/` `-` `.` `$` `>` `?` immediately followed by a word, the `live.chat` event carries three extra fields: `event.data.command` (the word without the prefix, lowercased), `event.data.args` (everything after the word, trimmed) and `event.data.prefix` (the character the viewer used). Plain chat carries none of them, and the host derives them from the comment itself, so a rule never strips prefixes or compares capitalization by hand. The picker lists the generic `live.*` family: those rules already receive every TikTok event of their kind, while platform-specific `tiktok.*` triggers and rules saved with them keep working unchanged.

Create a `live.chat` event with `event.data.command` equals (`eq`) `hello` — no prefix, lowercase. Log:

```text
Hello {{ event.user.uniqueId }}
```

Viewers can type `!hello`, `/hello` or `-hello` in any capitalization; the rule matches all of them because the command word is the real gate. Use a per-user cooldown of `30` seconds so one viewer cannot continually trigger it while another viewer still has an independent opportunity.

For a command with arguments, add a second condition `event.data.args` not equal (`neq`) to an empty value, so the bare command without arguments does not fire. Read the arguments in action templates as <code v-pre>{{ event.data.args }}</code> — a song request rule passes them straight to its search action, with no prefix-stripping configuration at all. Older rules that filter `event.data.comment` with starts-with keep working unchanged.

Moderator-only or subscriber-only reactions use the same field rule: add `event.user.isModerator` or `event.user.isSubscriber` with `is-true`. Either field can be `null` or absent when the platform does not report that role, so do not read `is-false` as a reliable “not a moderator” or “not a subscriber” gate unless inspected events explicitly carry `false`.

## Choose a comparison operator {#choose-a-comparison-operator}

Every operator compares the event value at its path against one value or a list of values.

| Operator | Comparison | Letters |
| --- | --- | --- |
| `eq` | Exact equality; numeric when both sides parse as numbers | Case-sensitive |
| `neq` | Inverted equality; with a list it reads “is none of” | Case-sensitive |
| `in` | Whole value equals one list entry, surrounding space ignored | Case-insensitive |
| `contains` | Substring anywhere in the value | Case-insensitive |
| `starts-with` | Prefix of the value | Case-insensitive |
| `not-starts-with` | Prefix absent; with a list, every prefix must be absent | Case-insensitive |
| `gt` `gte` `lt` `lte` | Numeric comparison; never matches plain text | — |
| `is-true` `is-false` | Boolean state, takes no compared value | — |

The empty-text trick from the command recipe depends on this table: `neq` against an empty value passes only when the field holds actual text, because an absent or empty field compares equal to it.

## Record a qualifying gift {#record-a-qualifying-gift}

Create a `tiktok.gift` event with `event.data.diamondCount` greater than or equal (`gte`) `10`. Log:

```text
Gift {{ event.data.giftName }} from {{ event.user.uniqueId }}
```

Inspect actual gift details first. A gift's diamond value, repeat count and completion flag are different fields. If you require a completion-only reaction, check that the incoming payload supplies `event.data.repeatEnd`, then use the boolean true condition. Do not infer one execution per completed combo from a name filter alone.

## Bound a shared reaction {#bound-a-shared-reaction}

Create a `tiktok.follow` event with a global cooldown of `10` seconds. Link a short log action. If two viewers follow during that interval, the global cooldown can suppress the later reaction. Use per-user scope instead when each viewer needs a separate allowance.

For multiple actions, order the list and keep all-actions mode when each step is required. Random mode chooses an action; it does not execute every step in random order. Add `core.delay` only when later steps should wait.

## Expected result and status {#expected-result-and-status}

These triggers, field filters and cooldown controls are available in the local engine. A run should correspond to an accepted matching event, subject to cooldown and enabled state. Provider-specific acceptance still needs your actual LIVE check.

## Recovery {#recovery}

If a recipe fails, return to a single log action, inspect the payload and temporarily simplify conditions. Do not disable limits on a busy stream while investigating. Audio, points, HTTP and plugin tests can perform real effects. Check [audio setup](../plugins/audio.md), [variables](variables.md) and [run diagnostics](../preferences/troubleshooting.md) before adding those dependencies.

Try it interactively before touching your real setup:

<DemoFrame scenario="automation" locale="en" panel="automation" title="Try the automations workspace" />

<TourFrame id="automationEventChat" locale="en" title="Guided tour: Chat events and commands" />

<TourFrame id="automationEventGift" locale="en" title="Guided tour: Gift events" />

<TourFrame id="automationEventSocial" locale="en" title="Guided tour: Social events" />

<TourFrame id="automationEventRoom" locale="en" title="Guided tour: Room events" />

<TourFrame id="automationActionHttp" locale="en" title="Guided tour: Webhook actions (HTTP)" />

<TourFrame id="automationActionVars" locale="en" title="Guided tour: Variables in actions" />
