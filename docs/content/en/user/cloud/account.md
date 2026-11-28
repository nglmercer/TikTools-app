---
title: "Sign in to your Cloud account"
docId: "user.cloud.account"
translationKey: "user.cloud.account"
locale: "en"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "287187cd5b4cfe9b54a32b812529b8ab726900984bb6f56b198dab3bfa369c09"
translationRevision: "287187cd5b4cfe9b54a32b812529b8ab726900984bb6f56b198dab3bfa369c09"
order: 10
---

# Sign in to your Cloud account {#sign-in-to-your-cloud-account}

## Goal and prerequisites {#goal-and-prerequisites}

Connect the desktop app to its configured Cloud service for account-based catalog and collaboration operations. You need network access, a system browser and a working operating system credential store. Local editing remains useful without Cloud; a Cloud session does not authenticate your TikTok LIVE connection.

## Sign in and verify identity {#sign-in-and-verify-identity}

1. Open **Settings → Account**. Read the current state before starting another login.
2. Select **Sign in**. The desktop starts a local callback receiver and opens the configured login page in the system browser.
3. Complete the service's login flow and return to TikTools. If the browser did not open, use the login URL shown by the app for this attempt. Treat that URL as private and do not post it publicly.
4. Wait for the account state to become signed in. Confirm the displayed name or email before opening a private catalog or team.
5. Open the Account diagnostics disclosure if the status reports an error. Use **Cancel** to abandon an unfinished attempt rather than leaving several attempts active.
6. When finished on a shared computer, select **Sign out** and verify the account state changed.

The native host handles the session token. It stores credentials through the operating system credential store and keeps only nonsecret status in the frontend. There is no plaintext-file fallback when secure storage is unavailable. A copied data folder is not a portable signed-in session.

## Back up to your account {#back-up-to-your-account}

When you are signed in, **Settings → Account** shows a **Backup and restore** panel. It saves your rules, profiles, settings and cloud files to your account so you can restore them on another device, and it has two tabs: **In the cloud** and **On this PC**.

1. On **In the cloud**, keep the suggested name or type your own, then select **Save to the cloud**. The backup appears in the list with its date, size and contents.
2. To keep a copy on this PC, open **On this PC** and select **Export file**, which downloads your current cloud data as a `.json` file. **Choose file…** loads such a file, shows what it contains and lets you either **Save to my account** under a name or restore it directly.
3. Each saved backup can be downloaded, restored or deleted. **Restore backup** first shows how many records, documents and files it will import, and nothing changes until you confirm with **Restore now**. Deleting asks for confirmation and cannot be undone.
4. Check the **Plan and storage** meters (Workspace, Assets, Overlays and Backups). Each one compares an item count and the space used with your plan's limits. When the backup count reaches its limit, saving is disabled until you delete one.

A backup never contains secrets, cookies or the local live-feed history. It is not a replacement for the closed-app copy described in [Back up and restore local work](../preferences/backups.md).

## Expected result and status {#expected-result-and-status}

Native sign-in, restore and sign-out are available in hosts built with Cloud authentication. A configured account can be restored on restart and revalidated with the service. An unconfigured or unsupported host cannot be fixed by entering a different TikTok cookie.

Service login availability and real provider/platform acceptance depend on the deployed service and your machine. Local validation does not prove every production sign-in route works.

## Recovery {#recovery}

For a cancelled or expired attempt, start a fresh login after closing the old one. For network or service errors, preserve the diagnostic code and retry after recovery. For a credential-store error, restore the operating system's secure-storage availability; do not paste a bearer token into settings or a support message. See [Changes](changes.md) for explicit synchronization and [collaboration](collaboration.md) for separate access grants.

## Operational details {#operational-details}

Sign-out deletes local credentials and clears the local account context before attempting server revocation on a best-effort basis. A signed-out UI confirms local removal, not successful remote token revocation during network failure. Use service-side session administration if your service provides it. Export relevant Diagnostics before signing out or changing a known account; that UI history is cleared. TikTok cookies and remote-host sessions are separate identities.

## Command line operations {#command-line-operations}

Every operation in this guide is also available from the CLI — offline, scriptable and agent-friendly. Usage lines are parser syntax and stay in English in every locale.

<!--@include: ../../../../.generated/cli-domain-cloud.en.md-->

See the [full command reference](../../developer/cli.md) for conventions, JSON output and destructive-operation markers.
