# Automation profiles, history, and synchronization implementation plan

## Objective

Implement non-global automation-profile semantics. A record's active profile is
not its owner, visibility is not ownership, and history/reset/review operations
must never affect records owned by another profile.

This plan supersedes the earlier browser-local baseline design. Browser state
is only a compatibility cache; the host library journal and a transactional
per-profile projection are authoritative.

## Invariants

1. **Ownership is explicit.** Every automation event/action has exactly one
   owning profile at a time. Ownership is assigned atomically with create,
   import, fork, restore, or transfer.
2. **Activation is separate.** The active profile controls runtime enablement,
   not record ownership or diff attribution.
3. **History is scoped.** Every history entry carries `hostId`, `profileId`,
   `profileGeneration`, `recordKind`, `recordId`, operation, actor, revision,
   and parent operation when grouped.
4. **No foreign reset.** Reset/review/mark-reviewed can only affect entries in
   the requested profile scope.
5. **One transaction.** Library mutation, journal receipt, ownership change,
   and history projection are committed atomically by the host.
6. **No ID reuse contamination.** Deleting and recreating a profile invalidates
   its history and baselines through a `profileGeneration` or equivalent
   tombstone generation.
7. **Cloud compatibility is versioned.** The existing global library document
   remains migration input or compatibility projection; it is not silently
   reinterpreted as per-profile truth.

## Phase 0 — Safety gate

Before exposing any new UI:

- disable or hide destructive global reset/review actions;
- make existing reset paths no-op with a clear error when they would cross
  profile ownership;
- add regression tests proving a switch of active profile cannot create bulk
  fake edits or delete foreign records.

## Phase 1 — Host ownership model

1. Add explicit ownership metadata to the host library mutation model:
   `ownerProfileId` plus `profileGeneration`.
2. Change create/save/import/fork so record mutation and profile assignment are
   one host transaction. Never write a new record to `default` first and then
   move it.
3. Add a first-class `record-assign-profile` operation with `fromProfileId`,
   `toProfileId`, `recordKind`, `recordId`, and library revision.
4. Decide and test transfer semantics:
   - it is not a content edit;
   - it appears as one grouped history operation;
   - review baselines update transactionally for both profiles.
5. Add migration that derives initial ownership from current pack membership.
   Ambiguities resolve conservatively to `default` and are reported.

## Phase 2 — Transactional history projection

Reuse the owner-library journal as the source of truth. Do not create a second
unrelated journal.

Add a SQLite projection written in the same transaction as the library mutation:

- `automation_profile_history` with scoped paging indexes;
- before/after payload envelopes where restore needs them;
- digest-only or redacted payloads for sensitive or oversized fields;
- `profileGeneration` in every row;
- parent/child grouping for profile switches and batch operations.

Receipts alone are insufficient because they do not retain enough before/after
state for diff display or restore. The projection is therefore required even
though the journal remains authoritative for ordering and replay.

## Phase 3 — Browser adapter compatibility

The existing global keys `automation-events` and `automation-actions` must stop
being authoritative.

Use scoped baseline keys conceptually shaped as:

```text
<hostId>.<profileId>.<profileGeneration>.<recordKind>
```

Each baseline entry is an envelope containing at least:

```json
{
  "record": {},
  "ownerProfileId": "tts",
  "profileGeneration": 3,
  "libraryRevision": 42,
  "capturedAt": 0
}
```

Rules:

- never migrate old global baselines as truth;
- invalidate baselines on profile delete/recreate in the same logical operation;
- use host history as the primary source once available;
- browser baselines are only a fallback for older hosts or offline transition.

## Phase 4 — UI semantics

1. Separate "changes" from "history" visually and in the model.
2. Scope review/reset controls to the selected owning profile, not merely the
   active runtime profile.
3. Group profile switches as one operation with derived counts/details; do not
   render them as dozens of independent user edits.
4. Restore behavior:
   - modified record: restore content without changing ownership unless the
     operation explicitly says otherwise;
   - deleted record: restore into the original owning profile if its generation
     still exists;
   - transferred record: never duplicate it independently in both profiles.
5. All destructive actions require a backend operation that rechecks ownership
   and revision.

## Phase 5 — Cloud synchronization migration

The current `automation_library_sync` document is global. Per-profile sync is
not greenfield and must be versioned.

Define:

- `automation-library-sync/v1`: existing global snapshot document;
- `automation-library-sync/v2`: profile-scoped documents plus a manifest.

Implementation decision for the first v2 migration: the profile documents are
logical sections inside the existing single `automation-profiles/library`
compare-and-set record rather than independent record keys. That record is the
only atomic write boundary the legacy sync API currently provides. Splitting
ownership across independent keys without an atomic batch commit could expose
half-written profile ownership, so the v2 manifest and profile sections keep
the explicit ownership model inside the atomic record. The backend validates
the v2 shape and rejects a legacy v1 overwrite of an existing v2 record.

Rules:

1. New hosts read v2 when present.
2. v1 may be retained temporarily as a compatibility projection for old hosts.
3. Migration from v1 derives ownership once using the same rules as local
   migration and records the migration revision.
4. Concurrent old-host writes cannot overwrite v2 profile ownership silently;
   they must either be rejected with a version error or merged through an
   explicit compatibility layer.
5. Decide before rollout whether v1 is eventually retired, frozen, or kept as a
   generated compatibility projection.

## Phase 6 — Privacy, retention, and limits

- classify sensitive action fields and redact them in history payloads;
- bound payload size and use digest-only fallback above the limit;
- define retention per profile and delete history with profile generation;
- include history in account export/delete policy;
- enforce paging and maximum grouped-operation detail counts.

## Verification matrix

Required tests before enabling the UI:

- create inside non-active profile does not touch `default`;
- switching active profile produces no fake content edits;
- transfer A → B appears as transfer, not delete plus independent create;
- reset in A never modifies or deletes records owned by B;
- delete/recreate profile cannot reuse stale baselines or history;
- host restart restores identical scoped history;
- cloud v1 → v2 migration preserves ownership and rejects unsafe downgrade writes;
- restore of modified/deleted/transferred records follows the ownership rules;
- payload redaction and oversized digest fallback are preserved.

## Implementation order

1. Safety gate.
2. Atomic ownership mutations.
3. Host journal/projection schema and migration.
4. Backend history query/reset/review operations.
5. Browser scoped adapter fallback.
6. UI grouping and scoped actions.
7. Cloud sync v2 and v1 interoperability.
8. Retention/privacy hardening and release verification.
