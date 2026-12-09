| Método | Efectos | Destructivo | Desktop | Concurrencia | Comandos durables |
| --- | --- | --- | --- | --- | --- |
| [`analytics.summary`](#rpc-analytics-summary) | false | false | false | — | false |
| [`app.state.get`](#rpc-app-state-get) | false | false | false | — | false |
| [`app.state.set`](#rpc-app-state-set) | true | false | false | — | false |
| [`app.update.check`](#rpc-app-update-check) | false | false | false | — | false |
| [`app.update.download`](#rpc-app-update-download) | true | false | false | — | false |
| [`app.update.install`](#rpc-app-update-install) | true | false | false | — | false |
| [`app.update.status`](#rpc-app-update-status) | false | false | false | — | false |
| [`automation.adopt`](#rpc-automation-adopt) | true | false | false | compare-and-set | true |
| [`automation.adoption.get`](#rpc-automation-adoption-get) | false | false | false | — | false |
| [`automation.adoption.resolve`](#rpc-automation-adoption-resolve) | true | false | false | exclusive-transition | false |
| [`automation.adoption.review_unknown`](#rpc-automation-adoption-review-unknown) | true | false | false | exclusive-transition | false |
| [`automation.adoption.submit`](#rpc-automation-adoption-submit) | true | false | false | exclusive-transition | false |
| [`automation.approval.activate`](#rpc-automation-approval-activate) | true | false | false | compare-and-set | true |
| [`automation.approval.get`](#rpc-automation-approval-get) | false | false | false | — | false |
| [`automation.approval.resolve`](#rpc-automation-approval-resolve) | true | false | false | exclusive-transition | false |
| [`automation.approval.review`](#rpc-automation-approval-review) | false | false | false | — | false |
| [`automation.approval.review_unknown`](#rpc-automation-approval-review-unknown) | true | false | false | exclusive-transition | false |
| [`automation.approval.revoke`](#rpc-automation-approval-revoke) | true | false | false | compare-and-set | true |
| [`automation.approval.submit`](#rpc-automation-approval-submit) | true | false | false | exclusive-transition | false |
| [`automation.authority.get`](#rpc-automation-authority-get) | false | false | false | — | false |
| [`automation.context`](#rpc-automation-context) | false | false | false | — | false |
| [`automation.create`](#rpc-automation-create) | true | false | false | compare-and-set | true |
| [`automation.definition.get`](#rpc-automation-definition-get) | false | false | false | — | false |
| [`automation.definition.resolve`](#rpc-automation-definition-resolve) | true | false | false | exclusive-transition | false |
| [`automation.definition.review_unknown`](#rpc-automation-definition-review-unknown) | true | false | false | exclusive-transition | false |
| [`automation.definition.submit`](#rpc-automation-definition-submit) | true | true | false | exclusive-transition | false |
| [`automation.delegation.preflight`](#rpc-automation-delegation-preflight) | false | false | false | — | false |
| [`automation.delete`](#rpc-automation-delete) | true | true | false | compare-and-set | true |
| [`automation.disable`](#rpc-automation-disable) | true | false | false | compare-and-set | true |
| [`automation.effects.get`](#rpc-automation-effects-get) | false | false | false | — | false |
| [`automation.effects.history`](#rpc-automation-effects-history) | false | false | false | — | false |
| [`automation.enable`](#rpc-automation-enable) | true | false | false | compare-and-set | true |
| [`automation.fire`](#rpc-automation-fire) | true | false | false | — | false |
| [`automation.get`](#rpc-automation-get) | false | false | false | — | false |
| [`automation.library.enqueue`](#rpc-automation-library-enqueue) | true | true | false | exclusive-transition | false |
| [`automation.library.get`](#rpc-automation-library-get) | false | false | false | — | false |
| [`automation.library.history`](#rpc-automation-library-history) | false | false | false | — | false |
| [`automation.library.resolve`](#rpc-automation-library-resolve) | true | false | false | exclusive-transition | false |
| [`automation.library.review_scope`](#rpc-automation-library-review-scope) | true | false | false | exclusive-transition | false |
| [`automation.library.review_unknown`](#rpc-automation-library-review-unknown) | true | false | false | exclusive-transition | false |
| [`automation.library.snapshot`](#rpc-automation-library-snapshot) | false | false | false | — | false |
| [`automation.library.submit`](#rpc-automation-library-submit) | true | true | false | exclusive-transition | false |
| [`automation.library.sync.now`](#rpc-automation-library-sync-now) | true | false | false | exclusive-transition | false |
| [`automation.library.sync.replace_unreadable`](#rpc-automation-library-sync-replace-unreadable) | true | false | false | exclusive-transition | false |
| [`automation.list`](#rpc-automation-list) | false | false | false | — | false |
| [`automation.manifest.get`](#rpc-automation-manifest-get) | false | false | false | — | false |
| [`automation.match`](#rpc-automation-match) | false | false | false | — | false |
| [`automation.nodes.list`](#rpc-automation-nodes-list) | false | false | false | — | false |
| [`automation.review`](#rpc-automation-review) | false | false | false | — | false |
| [`automation.runs`](#rpc-automation-runs) | false | false | false | — | false |
| [`automation.script.analyze`](#rpc-automation-script-analyze) | false | false | false | — | false |
| [`automation.set_enablement`](#rpc-automation-set-enablement) | true | false | false | exclusive-transition | false |
| [`automation.snapshot`](#rpc-automation-snapshot) | false | false | false | — | false |
| [`automation.source.get`](#rpc-automation-source-get) | false | false | false | — | false |
| [`automation.test`](#rpc-automation-test) | false | false | false | — | false |
| [`automation.update`](#rpc-automation-update) | true | false | false | compare-and-set | true |
| [`bundles.assets.delete`](#rpc-bundles-assets-delete) | true | false | false | — | false |
| [`bundles.assets.list`](#rpc-bundles-assets-list) | false | false | false | — | false |
| [`bundles.assets.setLabel`](#rpc-bundles-assets-set-label) | true | false | false | — | false |
| [`bundles.assets.upload`](#rpc-bundles-assets-upload) | true | false | false | — | false |
| [`bundles.overlays.create`](#rpc-bundles-overlays-create) | true | false | false | — | false |
| [`bundles.overlays.delete`](#rpc-bundles-overlays-delete) | true | false | false | — | false |
| [`bundles.overlays.list`](#rpc-bundles-overlays-list) | false | false | false | — | false |
| [`bundles.overlays.publicRead`](#rpc-bundles-overlays-public-read) | false | false | false | — | false |
| [`bundles.overlays.read`](#rpc-bundles-overlays-read) | false | false | false | — | false |
| [`bundles.overlays.revise`](#rpc-bundles-overlays-revise) | true | false | false | — | false |
| [`bundles.overlays.revision`](#rpc-bundles-overlays-revision) | false | false | false | — | false |
| [`bundles.overlays.revisions`](#rpc-bundles-overlays-revisions) | false | false | false | — | false |
| [`bundles.packages.create`](#rpc-bundles-packages-create) | true | false | false | — | false |
| [`bundles.packages.delete`](#rpc-bundles-packages-delete) | true | false | false | — | false |
| [`bundles.packages.preflight`](#rpc-bundles-packages-preflight) | false | false | false | — | false |
| [`bundles.packages.read`](#rpc-bundles-packages-read) | false | false | false | — | false |
| [`catalog.fork`](#rpc-catalog-fork) | true | false | false | — | false |
| [`catalog.item`](#rpc-catalog-item) | false | false | false | — | false |
| [`catalog.items`](#rpc-catalog-items) | false | false | false | — | false |
| [`catalog.mine`](#rpc-catalog-mine) | false | false | false | — | false |
| [`cloud.backup.create`](#rpc-cloud-backup-create) | false | false | false | — | false |
| [`cloud.backup.createNamed`](#rpc-cloud-backup-create-named) | true | false | false | — | false |
| [`cloud.backup.delete`](#rpc-cloud-backup-delete) | true | true | true | — | false |
| [`cloud.backup.get`](#rpc-cloud-backup-get) | false | false | false | — | false |
| [`cloud.backup.list`](#rpc-cloud-backup-list) | false | false | false | — | false |
| [`cloud.backup.preview`](#rpc-cloud-backup-preview) | false | false | false | — | false |
| [`cloud.backup.restore`](#rpc-cloud-backup-restore) | true | true | true | — | false |
| [`cloud.backup.restoreStored`](#rpc-cloud-backup-restore-stored) | true | true | true | — | false |
| [`cloud.login.begin`](#rpc-cloud-login-begin) | true | false | false | — | false |
| [`cloud.login.cancel`](#rpc-cloud-login-cancel) | true | false | false | — | false |
| [`cloud.login.code.resend`](#rpc-cloud-login-code-resend) | true | false | false | — | false |
| [`cloud.login.code.send`](#rpc-cloud-login-code-send) | true | false | false | — | false |
| [`cloud.login.code.submit`](#rpc-cloud-login-code-submit) | true | false | false | — | false |
| [`cloud.login.complete`](#rpc-cloud-login-complete) | true | false | false | — | false |
| [`cloud.login.open`](#rpc-cloud-login-open) | true | false | false | — | false |
| [`cloud.login.reserve`](#rpc-cloud-login-reserve) | true | false | false | — | false |
| [`cloud.logout`](#rpc-cloud-logout) | true | false | false | — | false |
| [`cloud.plan.get`](#rpc-cloud-plan-get) | false | false | false | — | false |
| [`cloud.restore`](#rpc-cloud-restore) | false | false | false | — | false |
| [`cloud.status`](#rpc-cloud-status) | false | false | false | — | false |
| [`cloudLibrary.list`](#rpc-cloud-library-list) | false | false | false | — | false |
| [`cloudLibrary.read`](#rpc-cloud-library-read) | false | false | false | — | false |
| [`collaboration.audit.list`](#rpc-collaboration-audit-list) | false | false | false | — | false |
| [`collaboration.commands.get`](#rpc-collaboration-commands-get) | false | false | false | — | false |
| [`collaboration.configure`](#rpc-collaboration-configure) | true | false | false | — | false |
| [`collaboration.grants.set`](#rpc-collaboration-grants-set) | true | false | false | — | false |
| [`collaboration.hello`](#rpc-collaboration-hello) | false | false | false | — | false |
| [`collaboration.invites.create`](#rpc-collaboration-invites-create) | true | false | false | — | false |
| [`collaboration.invites.list`](#rpc-collaboration-invites-list) | false | false | false | — | false |
| [`collaboration.invites.revoke`](#rpc-collaboration-invites-revoke) | true | false | false | — | false |
| [`collaboration.me`](#rpc-collaboration-me) | false | false | false | — | false |
| [`collaboration.principals.get`](#rpc-collaboration-principals-get) | false | false | false | — | false |
| [`collaboration.principals.list`](#rpc-collaboration-principals-list) | false | false | false | — | false |
| [`collaboration.principals.revoke`](#rpc-collaboration-principals-revoke) | true | false | false | — | false |
| [`collaboration.requests.approve`](#rpc-collaboration-requests-approve) | true | false | false | — | false |
| [`collaboration.requests.list`](#rpc-collaboration-requests-list) | false | false | false | — | false |
| [`collaboration.requests.reject`](#rpc-collaboration-requests-reject) | true | false | false | — | false |
| [`collaboration.resume`](#rpc-collaboration-resume) | false | false | false | — | false |
| [`collaboration.sessions.list`](#rpc-collaboration-sessions-list) | false | false | false | — | false |
| [`collaboration.sessions.revoke`](#rpc-collaboration-sessions-revoke) | true | false | false | — | false |
| [`collaboration.snapshot`](#rpc-collaboration-snapshot) | false | false | false | — | false |
| [`collaboration.status`](#rpc-collaboration-status) | false | false | false | — | false |
| [`collaboration.subscribe`](#rpc-collaboration-subscribe) | false | false | false | — | false |
| [`competitions.action`](#rpc-competitions-action) | false | false | false | — | false |
| [`competitions.cancel`](#rpc-competitions-cancel) | true | true | false | compare-and-set | true |
| [`competitions.candidates`](#rpc-competitions-candidates) | false | false | false | — | false |
| [`competitions.create`](#rpc-competitions-create) | true | false | false | — | false |
| [`competitions.delete`](#rpc-competitions-delete) | true | true | false | — | false |
| [`competitions.finish`](#rpc-competitions-finish) | true | false | false | — | false |
| [`competitions.get`](#rpc-competitions-get) | false | false | false | — | false |
| [`competitions.list`](#rpc-competitions-list) | false | false | false | — | false |
| [`competitions.markActionUncertain`](#rpc-competitions-mark-action-uncertain) | true | false | false | — | false |
| [`competitions.pause`](#rpc-competitions-pause) | true | false | false | compare-and-set | true |
| [`competitions.resolveAction`](#rpc-competitions-resolve-action) | true | false | false | — | false |
| [`competitions.results`](#rpc-competitions-results) | false | false | false | — | false |
| [`competitions.resume`](#rpc-competitions-resume) | true | false | false | compare-and-set | true |
| [`competitions.selectWinner`](#rpc-competitions-select-winner) | true | false | false | — | false |
| [`competitions.start`](#rpc-competitions-start) | true | false | false | compare-and-set | true |
| [`competitions.state`](#rpc-competitions-state) | false | false | false | — | false |
| [`competitions.summary`](#rpc-competitions-summary) | false | false | false | — | false |
| [`competitions.update`](#rpc-competitions-update) | true | false | false | — | false |
| [`creators.get`](#rpc-creators-get) | false | false | false | — | false |
| [`creators.history.clear`](#rpc-creators-history-clear) | true | true | false | — | false |
| [`creators.recent`](#rpc-creators-recent) | false | false | false | — | false |
| [`gifts.debug`](#rpc-gifts-debug) | false | false | false | — | false |
| [`gifts.list`](#rpc-gifts-list) | false | false | false | — | false |
| [`globals.delete`](#rpc-globals-delete) | true | true | false | — | false |
| [`globals.get`](#rpc-globals-get) | false | false | false | — | false |
| [`globals.list`](#rpc-globals-list) | false | false | false | — | false |
| [`globals.set`](#rpc-globals-set) | true | false | false | — | false |
| [`globals.typed.list`](#rpc-globals-typed-list) | false | false | false | — | false |
| [`globals.typed.replace`](#rpc-globals-typed-replace) | true | true | false | — | false |
| [`integrations.connect`](#rpc-integrations-connect) | true | false | false | — | false |
| [`integrations.connections`](#rpc-integrations-connections) | false | false | false | — | false |
| [`integrations.disconnect`](#rpc-integrations-disconnect) | true | false | false | — | false |
| [`integrations.events`](#rpc-integrations-events) | false | false | false | — | false |
| [`live.channels`](#rpc-live-channels) | false | false | false | — | false |
| [`live.connect`](#rpc-live-connect) | true | false | false | — | false |
| [`live.disconnect`](#rpc-live-disconnect) | true | false | false | — | false |
| [`live.history`](#rpc-live-history) | false | false | false | — | false |
| [`live.history.stats`](#rpc-live-history-stats) | false | false | false | — | false |
| [`live.monitor.start`](#rpc-live-monitor-start) | true | false | false | — | false |
| [`live.monitor.status`](#rpc-live-monitor-status) | false | false | false | — | false |
| [`live.monitor.stop`](#rpc-live-monitor-stop) | true | false | false | — | false |
| [`live.pick`](#rpc-live-pick) | true | false | false | — | false |
| [`live.status`](#rpc-live-status) | false | false | false | — | false |
| [`media.pick`](#rpc-media-pick) | true | false | true | — | false |
| [`media.validate`](#rpc-media-validate) | false | false | false | — | false |
| [`plugins.action.execute`](#rpc-plugins-action-execute) | true | false | false | — | false |
| [`plugins.diagnostics`](#rpc-plugins-diagnostics) | false | false | false | — | false |
| [`plugins.disable`](#rpc-plugins-disable) | true | false | false | — | false |
| [`plugins.enable`](#rpc-plugins-enable) | true | false | false | — | false |
| [`plugins.get`](#rpc-plugins-get) | false | false | false | — | false |
| [`plugins.health`](#rpc-plugins-health) | false | false | false | — | false |
| [`plugins.install`](#rpc-plugins-install) | true | false | false | — | false |
| [`plugins.install.set`](#rpc-plugins-install-set) | true | false | false | — | false |
| [`plugins.jobs.cancel`](#rpc-plugins-jobs-cancel) | true | false | false | — | false |
| [`plugins.jobs.get`](#rpc-plugins-jobs-get) | false | false | false | — | false |
| [`plugins.jobs.list`](#rpc-plugins-jobs-list) | false | false | false | — | false |
| [`plugins.list`](#rpc-plugins-list) | false | false | false | — | false |
| [`plugins.options`](#rpc-plugins-options) | false | false | false | — | false |
| [`plugins.packages.inspect`](#rpc-plugins-packages-inspect) | false | false | false | — | false |
| [`plugins.packages.install`](#rpc-plugins-packages-install) | true | false | false | — | false |
| [`plugins.packages.policy`](#rpc-plugins-packages-policy) | true | false | false | — | false |
| [`plugins.packages.receipts`](#rpc-plugins-packages-receipts) | false | false | false | — | false |
| [`plugins.packages.rollback`](#rpc-plugins-packages-rollback) | true | false | false | — | false |
| [`plugins.packages.update`](#rpc-plugins-packages-update) | true | false | false | — | false |
| [`plugins.packages.versions`](#rpc-plugins-packages-versions) | false | false | false | — | false |
| [`plugins.rescan`](#rpc-plugins-rescan) | true | false | false | — | false |
| [`plugins.restart`](#rpc-plugins-restart) | true | false | false | — | false |
| [`plugins.settings.get`](#rpc-plugins-settings-get) | false | false | false | — | false |
| [`plugins.settings.reset`](#rpc-plugins-settings-reset) | true | true | false | — | false |
| [`plugins.settings.set`](#rpc-plugins-settings-set) | true | false | false | — | false |
| [`plugins.start`](#rpc-plugins-start) | true | false | false | — | false |
| [`plugins.stop`](#rpc-plugins-stop) | true | false | false | — | false |
| [`plugins.token.import`](#rpc-plugins-token-import) | true | false | false | — | false |
| [`plugins.token.provision`](#rpc-plugins-token-provision) | true | false | false | — | false |
| [`plugins.ui-changed`](#rpc-plugins-ui-changed) | true | false | false | — | false |
| [`plugins.ui.assets`](#rpc-plugins-ui-assets) | false | false | false | — | false |
| [`plugins.ui.styles`](#rpc-plugins-ui-styles) | false | false | false | — | false |
| [`plugins.uninstall`](#rpc-plugins-uninstall) | true | true | false | — | false |
| [`plugins.updates.check`](#rpc-plugins-updates-check) | false | false | false | — | false |
| [`plugins.updates.list`](#rpc-plugins-updates-list) | false | false | false | — | false |
| [`points.adjust`](#rpc-points-adjust) | true | false | false | additive | true |
| [`points.config.get`](#rpc-points-config-get) | false | false | false | — | false |
| [`points.config.set`](#rpc-points-config-set) | true | false | false | — | false |
| [`points.info`](#rpc-points-info) | false | false | false | — | false |
| [`points.leaderboard`](#rpc-points-leaderboard) | false | false | false | — | false |
| [`points.reset`](#rpc-points-reset) | true | true | false | — | false |
| [`points.view`](#rpc-points-view) | false | false | false | — | false |
| [`points.viewer.get`](#rpc-points-viewer-get) | false | false | false | — | false |
| [`processors.list`](#rpc-processors-list) | false | false | false | — | false |
| [`processors.status`](#rpc-processors-status) | false | false | false | — | false |
| [`processors.test`](#rpc-processors-test) | false | false | false | — | false |
| [`publisher.create`](#rpc-publisher-create) | true | false | false | — | false |
| [`publisher.delete`](#rpc-publisher-delete) | true | false | false | — | false |
| [`publisher.keys`](#rpc-publisher-keys) | false | false | false | — | false |
| [`publisher.keys.enroll`](#rpc-publisher-keys-enroll) | true | false | false | — | false |
| [`publisher.list`](#rpc-publisher-list) | false | false | false | — | false |
| [`publisher.publication.request`](#rpc-publisher-publication-request) | true | false | false | — | false |
| [`publisher.releases.get`](#rpc-publisher-releases-get) | false | false | false | — | false |
| [`publisher.releases.submit`](#rpc-publisher-releases-submit) | true | false | false | — | false |
| [`publisher.uploads.send`](#rpc-publisher-uploads-send) | true | false | false | — | false |
| [`rankings.contribute`](#rpc-rankings-contribute) | true | false | false | — | false |
| [`rankings.create`](#rpc-rankings-create) | true | false | false | — | false |
| [`rankings.delete`](#rpc-rankings-delete) | true | true | false | — | false |
| [`rankings.get`](#rpc-rankings-get) | false | false | false | — | false |
| [`rankings.list`](#rpc-rankings-list) | false | false | false | — | false |
| [`rankings.metrics`](#rpc-rankings-metrics) | false | false | false | — | false |
| [`rankings.pause`](#rpc-rankings-pause) | true | false | false | — | false |
| [`rankings.reset`](#rpc-rankings-reset) | true | true | false | — | false |
| [`rankings.resume`](#rpc-rankings-resume) | true | false | false | — | false |
| [`rankings.snapshot`](#rpc-rankings-snapshot) | false | false | false | — | false |
| [`rankings.update`](#rpc-rankings-update) | true | false | false | — | false |
| [`registry.cloudCatalog`](#rpc-registry-cloud-catalog) | false | false | false | — | false |
| [`registry.cloudCatalogPaginationCapabilities`](#rpc-registry-cloud-catalog-pagination-capabilities) | false | false | false | — | false |
| [`registry.cloudCatalogSummaries`](#rpc-registry-cloud-catalog-summaries) | false | false | false | — | false |
| [`registry.cloudCatalogVersions`](#rpc-registry-cloud-catalog-versions) | false | false | false | — | false |
| [`registry.defaults.get`](#rpc-registry-defaults-get) | false | false | false | — | false |
| [`registry.defaults.set`](#rpc-registry-defaults-set) | true | false | false | — | false |
| [`registry.list`](#rpc-registry-list) | false | false | false | — | false |
| [`registry.package`](#rpc-registry-package) | false | false | false | — | false |
| [`registry.refresh`](#rpc-registry-refresh) | false | false | false | — | false |
| [`registry.search`](#rpc-registry-search) | false | false | false | — | false |
| [`rpc.discover`](#rpc-rpc-discover) | false | false | false | — | false |
| [`rpc.schema`](#rpc-rpc-schema) | false | false | false | — | false |
| [`sync.disable`](#rpc-sync-disable) | true | false | false | — | false |
| [`sync.enable`](#rpc-sync-enable) | true | false | false | — | false |
| [`sync.now`](#rpc-sync-now) | true | false | false | — | false |
| [`sync.resolve`](#rpc-sync-resolve) | true | false | false | — | false |
| [`sync.status`](#rpc-sync-status) | false | false | false | — | false |
| [`sync.uncertain.list`](#rpc-sync-uncertain-list) | false | false | false | — | false |
| [`sync.uncertain.resolve`](#rpc-sync-uncertain-resolve) | true | false | false | — | false |
| [`sync.uncertain.review`](#rpc-sync-uncertain-review) | false | false | false | — | false |
| [`sync.v2.changes.list`](#rpc-sync-v2-changes-list) | false | false | false | — | false |
| [`sync.v2.conflict.list`](#rpc-sync-v2-conflict-list) | false | false | false | — | false |
| [`sync.v2.conflict.resolve`](#rpc-sync-v2-conflict-resolve) | true | false | false | — | false |
| [`sync.v2.conflict.review`](#rpc-sync-v2-conflict-review) | false | false | false | — | false |
| [`sync.v2.discover`](#rpc-sync-v2-discover) | false | false | false | — | false |
| [`sync.v2.inventory.repair`](#rpc-sync-v2-inventory-repair) | true | false | false | — | false |
| [`sync.v2.inventory.review`](#rpc-sync-v2-inventory-review) | false | false | false | — | false |
| [`sync.v2.migrate`](#rpc-sync-v2-migrate) | true | false | false | — | false |
| [`sync.v2.now`](#rpc-sync-v2-now) | true | false | false | — | false |
| [`sync.v2.preview`](#rpc-sync-v2-preview) | false | false | false | — | false |
| [`sync.v2.rebuild`](#rpc-sync-v2-rebuild) | true | false | false | — | false |
| [`sync.v2.section`](#rpc-sync-v2-section) | true | false | false | — | false |
| [`sync.v2.selected`](#rpc-sync-v2-selected) | false | false | false | — | false |
| [`sync.v2.stagePluginSettings`](#rpc-sync-v2-stage-plugin-settings) | true | false | false | — | false |
| [`sync.v2.stagePreferences`](#rpc-sync-v2-stage-preferences) | true | false | false | — | false |
| [`sync.v2.stageVariables`](#rpc-sync-v2-stage-variables) | true | false | false | — | false |
| [`sync.v2.variables.apply`](#rpc-sync-v2-variables-apply) | true | true | false | — | false |
| [`sync.v2.variables.fetch`](#rpc-sync-v2-variables-fetch) | false | false | false | — | false |
| [`sync.v2.variables.review`](#rpc-sync-v2-variables-review) | false | false | false | — | false |
| [`sync.v2.variables.send`](#rpc-sync-v2-variables-send) | true | true | false | — | false |
| [`sync.v2.variables.withdraw`](#rpc-sync-v2-variables-withdraw) | true | true | false | — | false |
| [`system.doctor`](#rpc-system-doctor) | false | false | false | — | false |
| [`system.health`](#rpc-system-health) | false | false | false | — | false |
| [`system.info`](#rpc-system-info) | false | false | false | — | false |
| [`system.ping`](#rpc-system-ping) | false | false | false | — | false |
| [`system.requestInputAccess`](#rpc-system-request-input-access) | true | false | false | — | false |
| [`system.revealFile`](#rpc-system-reveal-file) | true | false | false | — | false |
| [`system.saveFile`](#rpc-system-save-file) | true | false | false | — | false |
| [`system.shutdown`](#rpc-system-shutdown) | true | true | false | — | false |
| [`system.snapshot`](#rpc-system-snapshot) | false | false | false | — | false |
| [`teams.accessible.list`](#rpc-teams-accessible-list) | false | false | false | — | false |
| [`teams.commands.run`](#rpc-teams-commands-run) | true | false | false | — | false |
| [`teams.devices.enroll`](#rpc-teams-devices-enroll) | true | false | false | — | false |
| [`teams.devices.list`](#rpc-teams-devices-list) | false | false | false | — | false |
| [`teams.devices.revoke`](#rpc-teams-devices-revoke) | true | false | false | — | false |
| [`teams.grants.list`](#rpc-teams-grants-list) | false | false | false | — | false |
| [`teams.grants.revoke`](#rpc-teams-grants-revoke) | true | false | false | — | false |
| [`teams.grants.update`](#rpc-teams-grants-update) | true | false | false | — | false |
| [`teams.host.start`](#rpc-teams-host-start) | true | false | false | — | false |
| [`teams.host.status`](#rpc-teams-host-status) | false | false | false | — | false |
| [`teams.host.stop`](#rpc-teams-host-stop) | true | false | false | — | false |
| [`teams.hosts.create`](#rpc-teams-hosts-create) | true | false | false | — | false |
| [`teams.hosts.get`](#rpc-teams-hosts-get) | false | false | false | — | false |
| [`teams.hosts.list`](#rpc-teams-hosts-list) | false | false | false | — | false |
| [`teams.hosts.update`](#rpc-teams-hosts-update) | true | false | false | — | false |
| [`teams.invitations.create`](#rpc-teams-invitations-create) | true | false | false | — | false |
| [`teams.invitations.list`](#rpc-teams-invitations-list) | false | false | false | — | false |
| [`teams.invitations.redeem`](#rpc-teams-invitations-redeem) | true | false | false | — | false |
| [`teams.invitations.revoke`](#rpc-teams-invitations-revoke) | true | false | false | — | false |
| [`teams.people.search`](#rpc-teams-people-search) | false | false | false | — | false |
| [`teams.requests.decide`](#rpc-teams-requests-decide) | true | false | false | — | false |
| [`teams.requests.list`](#rpc-teams-requests-list) | false | false | false | — | false |
| [`teams.sessions.list`](#rpc-teams-sessions-list) | false | false | false | — | false |
| [`teams.sessions.revoke`](#rpc-teams-sessions-revoke) | true | false | false | — | false |
| [`ui.feed.backfill`](#rpc-ui-feed-backfill) | false | false | false | — | false |
| [`ui.feed.browser`](#rpc-ui-feed-browser) | false | false | false | — | false |
| [`ui.feed.creator`](#rpc-ui-feed-creator) | false | false | false | — | false |
| [`widgets.copyDocumentUrl`](#rpc-widgets-copy-document-url) | true | false | true | — | false |
| [`widgets.documentsCreate`](#rpc-widgets-documents-create) | true | false | true | — | false |
| [`widgets.documentsDelete`](#rpc-widgets-documents-delete) | true | false | true | — | false |
| [`widgets.documentsEnsure`](#rpc-widgets-documents-ensure) | true | false | true | — | false |
| [`widgets.documentsGet`](#rpc-widgets-documents-get) | false | false | false | — | false |
| [`widgets.documentsList`](#rpc-widgets-documents-list) | false | false | false | — | false |
| [`widgets.documentsSave`](#rpc-widgets-documents-save) | true | false | true | — | false |
| [`widgets.status`](#rpc-widgets-status) | false | false | false | — | false |
| [`workflows.delete`](#rpc-workflows-delete) | true | true | false | compare-and-set | true |
| [`workflows.disable`](#rpc-workflows-disable) | true | false | false | compare-and-set | true |
| [`workflows.enable`](#rpc-workflows-enable) | true | false | false | compare-and-set | true |
| [`workflows.get`](#rpc-workflows-get) | false | false | false | — | false |
| [`workflows.list`](#rpc-workflows-list) | false | false | false | — | false |
| [`workflows.save`](#rpc-workflows-save) | true | false | false | compare-and-set | true |

### analytics.summary {#rpc-analytics-summary}

Descripción del contrato:

```text
Per-day analytics summary for a creator (defaults to the current one)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnalyticsSummaryParams",
  "type": "object",
  "properties": {
    "creatorUniqueId": {
      "type": [
        "string",
        "null"
      ]
    },
    "startDay": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    },
    "endDay": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    },
    "tzOffsetSecs": {
      "description": "System-zone offset in seconds east of UTC (local = UTC + offset).\nDay bounds are interpreted in that frame; `None`/0 keeps UTC days.",
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnalyticsSummaryResult",
  "type": "object",
  "properties": {
    "summary": true
  }
}
```

:::

### app.state.get {#rpc-app-state-get}

Descripción del contrato:

```text
Reads app state (all keys, or a filtered subset)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AppStateGetParams",
  "type": "object",
  "properties": {
    "keys": {
      "type": [
        "array",
        "null"
      ],
      "items": {
        "type": "string"
      },
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AppStateResult",
  "type": "object",
  "properties": {
    "state": {
      "type": "object",
      "additionalProperties": {
        "type": "string"
      }
    }
  },
  "required": [
    "state"
  ]
}
```

:::

### app.state.set {#rpc-app-state-set}

Descripción del contrato:

```text
Writes one app state key
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AppStateSetParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "value": {
      "type": "string"
    }
  },
  "required": [
    "key",
    "value"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AppStateResult",
  "type": "object",
  "properties": {
    "state": {
      "type": "object",
      "additionalProperties": {
        "type": "string"
      }
    }
  },
  "required": [
    "state"
  ]
}
```

:::

### app.update.check {#rpc-app-update-check}

Descripción del contrato:

```text
Check signed application update metadata
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CheckParams",
  "type": "object",
  "properties": {
    "channel": {
      "$ref": "#/$defs/UpdateChannel",
      "default": "stable"
    }
  },
  "additionalProperties": false,
  "$defs": {
    "UpdateChannel": {
      "type": "string",
      "enum": [
        "stable",
        "beta"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### app.update.download {#rpc-app-update-download}

Descripción del contrato:

```text
Download and verify the selected application update
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "NoUpdateParams",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### app.update.install {#rpc-app-update-install}

Descripción del contrato:

```text
Install requires trusted native desktop confirmation
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "NoUpdateParams",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### app.update.status {#rpc-app-update-status}

Descripción del contrato:

```text
Application updater status
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "NoUpdateParams",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.adopt {#rpc-automation-adopt}

Descripción del contrato:

```text
Explicit owner authority transfer; always leaves delegated record disabled
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationAdoptParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "acknowledgeAuthority": {
      "type": "boolean"
    },
    "reviewedVersions": {
      "type": [
        "array",
        "null"
      ],
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "id",
    "acknowledgeAuthority"
  ],
  "$defs": {
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.adoption.get {#rpc-automation-adoption-get}

Descripción del contrato:

```text
Owner-only durable adoption intent and recent metadata
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerAdoptionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerAdoptionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerAdoptionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerAdoptionOutcome"
        },
        "revision": {
          "type": [
            "string",
            "null"
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerAdoptionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    }
  }
}
```

:::

### automation.adoption.resolve {#rpc-automation-adoption-resolve}

Descripción del contrato:

```text
Queries original owner adoption outcome without dispatch
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerAdoptionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerAdoptionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerAdoptionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerAdoptionOutcome"
        },
        "revision": {
          "type": [
            "string",
            "null"
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerAdoptionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    }
  }
}
```

:::

### automation.adoption.review_unknown {#rpc-automation-adoption-review-unknown}

Descripción del contrato:

```text
Archives an explicitly reviewed unresolved owner intent without replay
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionReview",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "acknowledgeUnknown": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "commandId",
    "acknowledgeUnknown"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerAdoptionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerAdoptionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerAdoptionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerAdoptionOutcome"
        },
        "revision": {
          "type": [
            "string",
            "null"
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerAdoptionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    }
  }
}
```

:::

### automation.adoption.submit {#rpc-automation-adoption-submit}

Descripción del contrato:

```text
Persists native owner intent before reviewed authority transfer
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionSubmit",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "expectedRevision": {
      "type": "string"
    },
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "reviewedVersions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    },
    "acknowledgeAuthority": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "expectedRevision",
    "hostId",
    "hostInstanceId",
    "reviewedVersions",
    "acknowledgeAuthority"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerAdoptionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerAdoptionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerAdoptionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerAdoptionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerAdoptionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerAdoptionOutcome"
        },
        "revision": {
          "type": [
            "string",
            "null"
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerAdoptionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    }
  }
}
```

:::

### automation.approval.activate {#rpc-automation-approval-activate}

Descripción del contrato:

```text
Owner-only reviewed delegated approval and explicit activation; authority remains delegated
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ApprovalActivateParams",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "reviewedVersions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    },
    "manifestDigest": {
      "type": "string"
    },
    "enablePlan": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ApprovalEnablement"
      }
    },
    "acknowledgeEffects": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "reviewedVersions",
    "manifestDigest",
    "enablePlan",
    "acknowledgeEffects"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "ApprovalEnablement": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "enabled": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "enabled"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ApprovalActivateReceipt",
  "description": "A historical receipt for the exact post-transition binding, never a permit.",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "enabled": {
      "type": "boolean"
    },
    "approved": {
      "type": "boolean"
    },
    "policyVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "manifestDigest": {
      "type": "string"
    },
    "approvalGeneration": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "enabled",
    "approved",
    "policyVersion",
    "manifestDigest",
    "approvalGeneration"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

### automation.approval.get {#rpc-automation-approval-get}

Descripción del contrato:

```text
Owner-only pending approval operation and recent durable metadata
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerApprovalRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerApprovalIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerApprovalOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerApprovalOperation": {
      "type": "string",
      "enum": [
        "activate",
        "revoke"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerApprovalRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerApprovalOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerApprovalReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerApprovalOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerApprovalReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "approvalGeneration": {
          "type": "string"
        },
        "policyVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "manifestDigest": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "approvalGeneration"
      ]
    }
  }
}
```

:::

### automation.approval.resolve {#rpc-automation-approval-resolve}

Descripción del contrato:

```text
Looks up the original owner approval outcome without dispatch
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerApprovalRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerApprovalIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerApprovalOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerApprovalOperation": {
      "type": "string",
      "enum": [
        "activate",
        "revoke"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerApprovalRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerApprovalOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerApprovalReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerApprovalOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerApprovalReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "approvalGeneration": {
          "type": "string"
        },
        "policyVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "manifestDigest": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "approvalGeneration"
      ]
    }
  }
}
```

:::

### automation.approval.review {#rpc-automation-approval-review}

Descripción del contrato:

```text
Owner-only atomic saved source, execution manifest, current grants and approval state
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalReviewParams",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalReviewResult",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "source": true,
    "manifest": true,
    "subjects": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerApprovalSubject"
      }
    },
    "eligibility": {
      "$ref": "#/$defs/OwnerApprovalEligibility"
    },
    "approval": {
      "$ref": "#/$defs/OwnerApprovalStatus"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "kind",
    "id",
    "source",
    "subjects",
    "eligibility",
    "approval"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerApprovalSubject": {
      "type": "object",
      "properties": {
        "principalId": {
          "type": "string"
        },
        "sessionId": {
          "type": "string"
        },
        "grantRevision": {
          "type": "string"
        },
        "configurationRevision": {
          "type": "string"
        },
        "grant": {
          "$ref": "#/$defs/Grant"
        }
      },
      "additionalProperties": false,
      "required": [
        "principalId",
        "sessionId",
        "grantRevision",
        "configurationRevision",
        "grant"
      ]
    },
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    },
    "OwnerApprovalEligibility": {
      "type": "object",
      "properties": {
        "eligible": {
          "type": "boolean"
        },
        "reasonCode": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerApprovalBlockReason"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "eligible"
      ]
    },
    "OwnerApprovalBlockReason": {
      "type": "string",
      "enum": [
        "definition-missing",
        "no-delegated-subjects",
        "subjects-unavailable",
        "policy-unavailable"
      ]
    },
    "OwnerApprovalStatus": {
      "type": "object",
      "properties": {
        "state": {
          "$ref": "#/$defs/OwnerApprovalStatusKind"
        },
        "generation": {
          "type": [
            "string",
            "null"
          ]
        },
        "policyVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "manifestDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "current": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "state",
        "current"
      ]
    },
    "OwnerApprovalStatusKind": {
      "type": "string",
      "enum": [
        "none",
        "active",
        "invalidated",
        "revoked"
      ]
    }
  }
}
```

:::

### automation.approval.review_unknown {#rpc-automation-approval-review-unknown}

Descripción del contrato:

```text
Archives an explicitly reviewed unresolved owner approval without replay
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalReviewUnknown",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "acknowledgeUnknown": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "commandId",
    "acknowledgeUnknown"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerApprovalRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerApprovalIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerApprovalOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerApprovalOperation": {
      "type": "string",
      "enum": [
        "activate",
        "revoke"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerApprovalRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerApprovalOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerApprovalReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerApprovalOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerApprovalReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "approvalGeneration": {
          "type": "string"
        },
        "policyVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "manifestDigest": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "approvalGeneration"
      ]
    }
  }
}
```

:::

### automation.approval.revoke {#rpc-automation-approval-revoke}

Descripción del contrato:

```text
Owner-only durable revocation of future delegated execution
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ApprovalRevokeParams",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "acknowledgeRevocation": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "acknowledgeRevocation"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ApprovalRevokeReceipt",
  "description": "Revocation fences future delegated work; it does not undo dispatched work.",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "revoked": {
      "type": "boolean"
    },
    "approvalGeneration": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "revoked",
    "approvalGeneration"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

### automation.approval.submit {#rpc-automation-approval-submit}

Descripción del contrato:

```text
Persists a native owner intent before reviewed activation or revocation
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalSubmit",
  "oneOf": [
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "activate"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "reviewedVersions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ResourceVersion"
          }
        },
        "manifestDigest": {
          "type": "string"
        },
        "enablePlan": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ApprovalEnablement"
          }
        },
        "acknowledgeEffects": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostId",
        "hostInstanceId",
        "reviewedVersions",
        "manifestDigest",
        "enablePlan",
        "acknowledgeEffects"
      ]
    },
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "revoke"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "acknowledgeRevocation": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostId",
        "hostInstanceId",
        "acknowledgeRevocation"
      ]
    }
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "ApprovalEnablement": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "enabled": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "enabled"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerApprovalState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerApprovalRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerApprovalIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerApprovalOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerApprovalOperation": {
      "type": "string",
      "enum": [
        "activate",
        "revoke"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerApprovalRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerApprovalIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerApprovalOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerApprovalReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerApprovalOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerApprovalReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "approvalGeneration": {
          "type": "string"
        },
        "policyVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "manifestDigest": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "approvalGeneration"
      ]
    }
  }
}
```

:::

### automation.authority.get {#rpc-automation-authority-get}

Descripción del contrato:

```text
Owner-only retained behavior provenance and generation
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.context {#rpc-automation-context}

Descripción del contrato:

```text
Last automation event observed, for context panels and previews (eventType narrows to one trigger)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationContextParams",
  "type": "object",
  "properties": {
    "eventType": {
      "description": "Return the last envelope of this type instead of the global last\nevent. Callers emulating one trigger pass it so previews replay real\ndata of the right shape.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationContextResult",
  "type": "object",
  "properties": {
    "event": true,
    "capturedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  }
}
```

:::

### automation.create {#rpc-automation-create}

Descripción del contrato:

```text
Creates a behavior event or action (id generated when omitted)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationCreateParams",
  "type": "object",
  "properties": {
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "record": true
  },
  "required": [
    "record"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.definition.get {#rpc-automation-definition-get}

Descripción del contrato:

```text
Owner-only pending definition write and recent durable metadata
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerDefinitionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerDefinitionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerDefinitionOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerDefinitionOperation": {
      "type": "string",
      "enum": [
        "create",
        "update",
        "delete",
        "enable",
        "disable"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerDefinitionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerDefinitionOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerDefinitionReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerDefinitionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerDefinitionReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "deleted": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.definition.resolve {#rpc-automation-definition-resolve}

Descripción del contrato:

```text
Looks up the original Owner definition outcome without dispatch or historical source
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerDefinitionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerDefinitionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerDefinitionOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerDefinitionOperation": {
      "type": "string",
      "enum": [
        "create",
        "update",
        "delete",
        "enable",
        "disable"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerDefinitionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerDefinitionOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerDefinitionReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerDefinitionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerDefinitionReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "deleted": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.definition.review_unknown {#rpc-automation-definition-review-unknown}

Descripción del contrato:

```text
Archives explicitly reviewed uncertainty for the original Owner definition identity
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionReviewUnknown",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "acknowledgeUnknown": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "commandId",
    "acknowledgeUnknown"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerDefinitionRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerDefinitionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerDefinitionOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerDefinitionOperation": {
      "type": "string",
      "enum": [
        "create",
        "update",
        "delete",
        "enable",
        "disable"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerDefinitionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerDefinitionOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerDefinitionReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerDefinitionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerDefinitionReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "deleted": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.definition.submit {#rpc-automation-definition-submit}

Descripción del contrato:

```text
Persists a native Owner intent before one checked create, update, delete or enablement write
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionSubmit",
  "oneOf": [
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "create"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "record": true,
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "record",
        "expectedRevision",
        "hostId",
        "hostInstanceId"
      ]
    },
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "update"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "record": true,
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "record",
        "expectedRevision",
        "hostId",
        "hostInstanceId"
      ]
    },
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "delete"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostId",
        "hostInstanceId"
      ]
    },
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "enable"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostId",
        "hostInstanceId"
      ]
    },
    {
      "type": "object",
      "properties": {
        "operation": {
          "type": "string",
          "const": "disable"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostId",
        "hostInstanceId"
      ]
    }
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerDefinitionSubmission",
  "type": "object",
  "properties": {
    "state": {
      "$ref": "#/$defs/OwnerDefinitionState"
    },
    "acknowledgement": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerDefinitionAcknowledgement"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "state"
  ],
  "$defs": {
    "OwnerDefinitionState": {
      "type": "object",
      "properties": {
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "pending": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerDefinitionIntent"
            },
            {
              "type": "null"
            }
          ]
        },
        "recent": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/OwnerDefinitionRecord"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "hostId",
        "hostInstanceId",
        "recent"
      ]
    },
    "OwnerDefinitionIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerDefinitionOperation"
        },
        "kind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "id": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "kind",
        "id",
        "expectedRevision",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerDefinitionOperation": {
      "type": "string",
      "enum": [
        "create",
        "update",
        "delete",
        "enable",
        "disable"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerDefinitionRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerDefinitionIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerDefinitionOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerDefinitionReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerDefinitionOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerDefinitionReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "recordDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "deleted": {
          "type": [
            "boolean",
            "null"
          ]
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "affectedResources"
      ]
    },
    "OwnerDefinitionAcknowledgement": {
      "description": "Returned only by the original successful submission. Recovery surfaces\ncontain metadata, so they cannot silently replace an editor's newer draft.",
      "type": "object",
      "properties": {
        "value": true,
        "resourceVersions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ResourceVersion"
          }
        },
        "command": {
          "$ref": "#/$defs/CommandReceipt"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "value",
        "resourceVersions",
        "command",
        "hostInstanceId"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "CommandReceipt": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "state": {
          "$ref": "#/$defs/CommandState"
        },
        "resource": {
          "anyOf": [
            {
              "$ref": "#/$defs/CommandResource"
            },
            {
              "type": "null"
            }
          ]
        },
        "committedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        }
      },
      "required": [
        "commandId",
        "state"
      ]
    },
    "CommandState": {
      "type": "string",
      "enum": [
        "accepted",
        "running",
        "succeeded",
        "failed",
        "unknown"
      ]
    },
    "CommandResource": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id",
        "scope"
      ]
    }
  }
}
```

:::

### automation.delegation.preflight {#rpc-automation-delegation-preflight}

Descripción del contrato:

```text
Owner-only advisory reusable-grant check; never an execution permit
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationManifestParams",
  "description": "A saved definition only; caller JSON cannot provide authority or a candidate.",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.delete {#rpc-automation-delete}

Descripción del contrato:

```text
Deletes a behavior event or action
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationDeleteResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "deleted"
  ]
}
```

:::

### automation.disable {#rpc-automation-disable}

Descripción del contrato:

```text
Sets behavior event or action enablement
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.effects.get {#rpc-automation-effects-get}

Descripción del contrato:

```text
Owner-only metadata receipt lookup; never retries an effect
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "EffectGetParams",
  "type": "object",
  "properties": {
    "effectId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "effectId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Nullable_EffectReceipt",
  "anyOf": [
    {
      "$ref": "#/$defs/EffectReceipt"
    },
    {
      "type": "null"
    }
  ],
  "$defs": {
    "EffectReceipt": {
      "description": "Deliberately excludes definitions, requests, destinations, settings, errors\nand response payloads. An expired receipt retains its deduplication identity.",
      "type": "object",
      "properties": {
        "effectId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/EffectKind"
        },
        "state": {
          "$ref": "#/$defs/EffectState"
        },
        "acceptedAt": {
          "type": "integer",
          "format": "int64"
        },
        "updatedAt": {
          "type": "integer",
          "format": "int64"
        },
        "outcomeExpired": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effectId",
        "kind",
        "state",
        "acceptedAt",
        "updatedAt",
        "outcomeExpired"
      ]
    },
    "EffectKind": {
      "type": "string",
      "enum": [
        "http",
        "audio",
        "plugin",
        "emit",
        "script"
      ]
    },
    "EffectState": {
      "type": "string",
      "enum": [
        "accepted",
        "dispatched",
        "succeeded",
        "failed",
        "unknown"
      ]
    }
  }
}
```

:::

### automation.effects.history {#rpc-automation-effects-history}

Descripción del contrato:

```text
Owner-only bounded metadata receipt history, including uncertain outcomes
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "EffectHistoryParams",
  "type": "object",
  "properties": {
    "before": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false,
  "required": [
    "limit"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "EffectHistory",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/EffectReceipt"
      }
    },
    "nextBefore": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "items"
  ],
  "$defs": {
    "EffectReceipt": {
      "description": "Deliberately excludes definitions, requests, destinations, settings, errors\nand response payloads. An expired receipt retains its deduplication identity.",
      "type": "object",
      "properties": {
        "effectId": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/EffectKind"
        },
        "state": {
          "$ref": "#/$defs/EffectState"
        },
        "acceptedAt": {
          "type": "integer",
          "format": "int64"
        },
        "updatedAt": {
          "type": "integer",
          "format": "int64"
        },
        "outcomeExpired": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effectId",
        "kind",
        "state",
        "acceptedAt",
        "updatedAt",
        "outcomeExpired"
      ]
    },
    "EffectKind": {
      "type": "string",
      "enum": [
        "http",
        "audio",
        "plugin",
        "emit",
        "script"
      ]
    },
    "EffectState": {
      "type": "string",
      "enum": [
        "accepted",
        "dispatched",
        "succeeded",
        "failed",
        "unknown"
      ]
    }
  }
}
```

:::

### automation.enable {#rpc-automation-enable}

Descripción del contrato:

```text
Sets behavior event or action enablement
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.fire {#rpc-automation-fire}

Descripción del contrato:

```text
Fires a synthetic event through the live pipeline: really triggers matching events and executes their actions (no dry run)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationFireParams",
  "type": "object",
  "properties": {
    "trigger": {
      "description": "Trigger to fire (`tiktok.gift`, ...). Required: firing needs a type.",
      "type": "string"
    },
    "event": {
      "description": "Optional custom envelope used as-is (fresh id/timestamp, type forced\nto `trigger`). Absent: last live envelope of the trigger, else the\nper-type sample.",
      "default": null
    },
    "record": {
      "description": "Optional editor draft to test-fire: runs when its trigger and\nfilters match, even when unsaved or disabled. Its saved twin, if\nany, is skipped so one fire never executes the same event twice.",
      "default": null
    }
  },
  "required": [
    "trigger"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.get {#rpc-automation-get}

Descripción del contrato:

```text
One behavior event or action by id
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.library.enqueue {#rpc-automation-library-enqueue}

Descripción del contrato:

```text
Durably admit one Owner graph/catalog transaction and complete it asynchronously
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibrarySubmit",
  "type": "object",
  "properties": {
    "mutation": {
      "$ref": "#/$defs/OwnerLibraryMutation"
    },
    "expectedRevision": {
      "type": "string"
    },
    "definitionDigest": {
      "type": "string"
    },
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "provenance": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryCloudProvenance"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "mutation",
    "expectedRevision",
    "definitionDigest",
    "hostId",
    "hostInstanceId"
  ],
  "$defs": {
    "OwnerLibraryMutation": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "create-profile"
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            },
            "description": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id",
            "name",
            "description"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "switch-profile"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-profile"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "rename-profile"
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id",
            "name"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "apply-template"
            },
            "entry": {
              "$ref": "#/$defs/OwnerLibraryEntry"
            },
            "profileId": {
              "type": "string"
            },
            "additionalEntries": {
              "type": [
                "array",
                "null"
              ],
              "items": {
                "$ref": "#/$defs/OwnerLibraryEntry"
              }
            },
            "templates": {
              "type": [
                "array",
                "null"
              ],
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "entry",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "import-profile"
            },
            "profile": {
              "$ref": "#/$defs/OwnerLibraryProfile"
            },
            "entries": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/OwnerLibraryEntry"
              }
            },
            "templates": {
              "type": [
                "array",
                "null"
              ],
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "profile",
            "entries"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "save-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "record": true,
            "profileId": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "record",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "assign-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "id": {
              "type": "string"
            },
            "profileId": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "id",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "reset-profile"
            },
            "profileId": {
              "type": "string"
            },
            "profileGeneration": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "kind": {
              "anyOf": [
                {
                  "$ref": "#/$defs/AutomationKind"
                },
                {
                  "type": "null"
                }
              ]
            },
            "recordId": {
              "type": [
                "string",
                "null"
              ]
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "profileId",
            "profileGeneration"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "import-templates"
            },
            "templates": {
              "type": "array",
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "templates"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-template"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        }
      ]
    },
    "OwnerLibraryEntry": {
      "type": "object",
      "properties": {
        "actions": {
          "type": "array",
          "items": true
        },
        "event": true
      },
      "additionalProperties": false,
      "required": [
        "actions",
        "event"
      ]
    },
    "OwnerLibraryProfile": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "description": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "description"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibrarySubmission",
  "type": "object",
  "properties": {
    "state": {
      "$ref": "#/$defs/OwnerLibraryState"
    },
    "acknowledgement": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryAcknowledgement"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "state"
  ],
  "$defs": {
    "OwnerLibraryState": {
      "type": "object",
      "properties": {
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "pending": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryIntent"
            },
            {
              "type": "null"
            }
          ]
        },
        "recent": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/OwnerLibraryRecord"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "hostId",
        "hostInstanceId",
        "recent"
      ]
    },
    "OwnerLibraryIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "target": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "commandHash": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryCloudProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "target",
        "expectedRevision",
        "definitionDigest",
        "commandHash",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    },
    "OwnerLibraryRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerLibraryOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerLibraryOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerLibraryReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "catalogDigest": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "versionsDigest": {
          "type": "string"
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "catalogDigest",
        "definitionDigest",
        "versionsDigest",
        "affectedResources"
      ]
    },
    "OwnerLibraryAcknowledgement": {
      "type": "object",
      "properties": {
        "value": {
          "$ref": "#/$defs/OwnerLibraryReceipt"
        },
        "resourceVersions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ResourceVersion"
          }
        },
        "command": {
          "$ref": "#/$defs/CommandReceipt"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "value",
        "resourceVersions",
        "command",
        "hostInstanceId"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "CommandReceipt": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "state": {
          "$ref": "#/$defs/CommandState"
        },
        "resource": {
          "anyOf": [
            {
              "$ref": "#/$defs/CommandResource"
            },
            {
              "type": "null"
            }
          ]
        },
        "committedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        }
      },
      "required": [
        "commandId",
        "state"
      ]
    },
    "CommandState": {
      "type": "string",
      "enum": [
        "accepted",
        "running",
        "succeeded",
        "failed",
        "unknown"
      ]
    },
    "CommandResource": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id",
        "scope"
      ]
    }
  }
}
```

:::

### automation.library.get {#rpc-automation-library-get}

Descripción del contrato:

```text
Owner-only pending library intent and recent metadata outcomes
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerLibraryRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerLibraryIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "target": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "commandHash": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryCloudProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "target",
        "expectedRevision",
        "definitionDigest",
        "commandHash",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    },
    "OwnerLibraryRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerLibraryOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerLibraryOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerLibraryReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "catalogDigest": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "versionsDigest": {
          "type": "string"
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "catalogDigest",
        "definitionDigest",
        "versionsDigest",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.library.history {#rpc-automation-library-history}

Descripción del contrato:

```text
Owner-only scoped automation profile history with exact generation and bounded paging
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryHistoryQuery",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "profileId": {
      "type": "string"
    },
    "profileGeneration": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "before": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "profileId",
    "profileGeneration",
    "limit"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryHistoryPage",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "profileId": {
      "type": "string"
    },
    "profileGeneration": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "reviewedHistoryId": {
      "type": "string"
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerLibraryHistoryEntry"
      }
    },
    "nextBefore": {
      "type": [
        "string",
        "null"
      ]
    },
    "truncated": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "profileId",
    "profileGeneration",
    "reviewedHistoryId",
    "items",
    "truncated"
  ],
  "$defs": {
    "OwnerLibraryHistoryEntry": {
      "type": "object",
      "properties": {
        "historyId": {
          "type": "string"
        },
        "hostId": {
          "type": "string"
        },
        "commandId": {
          "type": "string"
        },
        "libraryRevision": {
          "type": "string"
        },
        "groupId": {
          "type": "string"
        },
        "parentOperation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryRecordOperation"
        },
        "profileId": {
          "type": "string"
        },
        "profileGeneration": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "recordKind": {
          "$ref": "#/$defs/AutomationKind"
        },
        "recordId": {
          "type": "string"
        },
        "recordRevision": {
          "type": "string"
        },
        "beforeOwnerProfileId": {
          "type": [
            "string",
            "null"
          ]
        },
        "afterOwnerProfileId": {
          "type": [
            "string",
            "null"
          ]
        },
        "beforePayloadState": {
          "$ref": "#/$defs/OwnerLibraryHistoryPayloadState"
        },
        "before": true,
        "beforeDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "afterPayloadState": {
          "$ref": "#/$defs/OwnerLibraryHistoryPayloadState"
        },
        "after": true,
        "afterDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "actorPrincipalId": {
          "type": [
            "string",
            "null"
          ]
        },
        "actorSessionId": {
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "historyId",
        "hostId",
        "commandId",
        "libraryRevision",
        "groupId",
        "parentOperation",
        "operation",
        "profileId",
        "profileGeneration",
        "recordKind",
        "recordId",
        "recordRevision",
        "beforePayloadState",
        "afterPayloadState",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryRecordOperation": {
      "type": "string",
      "enum": [
        "record-create",
        "record-update",
        "record-delete",
        "record-transfer"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerLibraryHistoryPayloadState": {
      "type": "string",
      "enum": [
        "none",
        "full",
        "digest",
        "redacted"
      ]
    }
  }
}
```

:::

### automation.library.resolve {#rpc-automation-library-resolve}

Descripción del contrato:

```text
Read the original library outcome without source or another dispatch
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerLibraryRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerLibraryIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "target": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "commandHash": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryCloudProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "target",
        "expectedRevision",
        "definitionDigest",
        "commandHash",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    },
    "OwnerLibraryRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerLibraryOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerLibraryOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerLibraryReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "catalogDigest": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "versionsDigest": {
          "type": "string"
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "catalogDigest",
        "definitionDigest",
        "versionsDigest",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.library.review_scope {#rpc-automation-library-review-scope}

Descripción del contrato:

```text
Advance one exact host/profile/generation review watermark without touching records
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryProfileReview",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "profileId": {
      "type": "string"
    },
    "profileGeneration": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "profileId",
    "profileGeneration"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryProfileReviewState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "profileId": {
      "type": "string"
    },
    "profileGeneration": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "reviewedHistoryId": {
      "type": "string"
    },
    "updatedAt": {
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "profileId",
    "profileGeneration",
    "reviewedHistoryId",
    "updatedAt"
  ]
}
```

:::

### automation.library.review_unknown {#rpc-automation-library-review-unknown}

Descripción del contrato:

```text
Archive explicitly reviewed uncertainty for the original Owner library command
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryReviewUnknown",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "acknowledgeUnknown": {
      "type": "boolean"
    }
  },
  "additionalProperties": false,
  "required": [
    "commandId",
    "acknowledgeUnknown"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryState",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "pending": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        {
          "type": "null"
        }
      ]
    },
    "recent": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OwnerLibraryRecord"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "recent"
  ],
  "$defs": {
    "OwnerLibraryIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "target": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "commandHash": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryCloudProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "target",
        "expectedRevision",
        "definitionDigest",
        "commandHash",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    },
    "OwnerLibraryRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerLibraryOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerLibraryOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerLibraryReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "catalogDigest": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "versionsDigest": {
          "type": "string"
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "catalogDigest",
        "definitionDigest",
        "versionsDigest",
        "affectedResources"
      ]
    }
  }
}
```

:::

### automation.library.snapshot {#rpc-automation-library-snapshot}

Descripción del contrato:

```text
Coherent Owner graph, profile and custom template catalog with its reviewed digest
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibrarySnapshot",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "revision": {
      "type": "string"
    },
    "definitionDigest": {
      "type": "string"
    },
    "profileGenerations": {
      "description": "Exact current generation of every live owning profile, including\n`default`. Generation is snapshot metadata, not editable catalog data.",
      "type": "object",
      "additionalProperties": {
        "type": "integer",
        "format": "uint32",
        "minimum": 0
      }
    },
    "catalog": {
      "$ref": "#/$defs/OwnerLibraryCatalog"
    },
    "definitions": true,
    "resourceVersions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "hostInstanceId",
    "revision",
    "definitionDigest",
    "profileGenerations",
    "catalog",
    "definitions",
    "resourceVersions"
  ],
  "$defs": {
    "OwnerLibraryCatalog": {
      "type": "object",
      "properties": {
        "packs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/OwnerLibraryPack"
          }
        },
        "activeId": {
          "type": "string"
        },
        "templates": {
          "type": "array",
          "items": true
        }
      },
      "additionalProperties": false,
      "required": [
        "packs",
        "activeId",
        "templates"
      ]
    },
    "OwnerLibraryPack": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "description": {
          "type": "string"
        },
        "eventIds": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "actionIds": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "description",
        "eventIds",
        "actionIds"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    }
  }
}
```

:::

### automation.library.submit {#rpc-automation-library-submit}

Descripción del contrato:

```text
One durable Owner graph/catalog transaction bound to its reviewed library snapshot
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibrarySubmit",
  "type": "object",
  "properties": {
    "mutation": {
      "$ref": "#/$defs/OwnerLibraryMutation"
    },
    "expectedRevision": {
      "type": "string"
    },
    "definitionDigest": {
      "type": "string"
    },
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "provenance": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryCloudProvenance"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "mutation",
    "expectedRevision",
    "definitionDigest",
    "hostId",
    "hostInstanceId"
  ],
  "$defs": {
    "OwnerLibraryMutation": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "create-profile"
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            },
            "description": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id",
            "name",
            "description"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "switch-profile"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-profile"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "rename-profile"
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id",
            "name"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "apply-template"
            },
            "entry": {
              "$ref": "#/$defs/OwnerLibraryEntry"
            },
            "profileId": {
              "type": "string"
            },
            "additionalEntries": {
              "type": [
                "array",
                "null"
              ],
              "items": {
                "$ref": "#/$defs/OwnerLibraryEntry"
              }
            },
            "templates": {
              "type": [
                "array",
                "null"
              ],
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "entry",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "import-profile"
            },
            "profile": {
              "$ref": "#/$defs/OwnerLibraryProfile"
            },
            "entries": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/OwnerLibraryEntry"
              }
            },
            "templates": {
              "type": [
                "array",
                "null"
              ],
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "profile",
            "entries"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "save-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "record": true,
            "profileId": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "record",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "assign-record"
            },
            "kind": {
              "$ref": "#/$defs/AutomationKind"
            },
            "id": {
              "type": "string"
            },
            "profileId": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "kind",
            "id",
            "profileId"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "reset-profile"
            },
            "profileId": {
              "type": "string"
            },
            "profileGeneration": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "kind": {
              "anyOf": [
                {
                  "$ref": "#/$defs/AutomationKind"
                },
                {
                  "type": "null"
                }
              ]
            },
            "recordId": {
              "type": [
                "string",
                "null"
              ]
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "profileId",
            "profileGeneration"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "import-templates"
            },
            "templates": {
              "type": "array",
              "items": true
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "templates"
          ]
        },
        {
          "type": "object",
          "properties": {
            "operation": {
              "type": "string",
              "const": "delete-template"
            },
            "id": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "operation",
            "id"
          ]
        }
      ]
    },
    "OwnerLibraryEntry": {
      "type": "object",
      "properties": {
        "actions": {
          "type": "array",
          "items": true
        },
        "event": true
      },
      "additionalProperties": false,
      "required": [
        "actions",
        "event"
      ]
    },
    "OwnerLibraryProfile": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "description": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "description"
      ]
    },
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibrarySubmission",
  "type": "object",
  "properties": {
    "state": {
      "$ref": "#/$defs/OwnerLibraryState"
    },
    "acknowledgement": {
      "anyOf": [
        {
          "$ref": "#/$defs/OwnerLibraryAcknowledgement"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "state"
  ],
  "$defs": {
    "OwnerLibraryState": {
      "type": "object",
      "properties": {
        "hostId": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "pending": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryIntent"
            },
            {
              "type": "null"
            }
          ]
        },
        "recent": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/OwnerLibraryRecord"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "hostId",
        "hostInstanceId",
        "recent"
      ]
    },
    "OwnerLibraryIntent": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "operation": {
          "$ref": "#/$defs/OwnerLibraryOperation"
        },
        "target": {
          "type": "string"
        },
        "expectedRevision": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "commandHash": {
          "type": "string"
        },
        "hostInstanceId": {
          "type": "string"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryCloudProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "commandId",
        "operation",
        "target",
        "expectedRevision",
        "definitionDigest",
        "commandHash",
        "hostInstanceId",
        "createdAt"
      ]
    },
    "OwnerLibraryOperation": {
      "type": "string",
      "enum": [
        "create-profile",
        "switch-profile",
        "delete-profile",
        "rename-profile",
        "apply-template",
        "import-profile",
        "save-record",
        "delete-record",
        "assign-record",
        "reset-profile",
        "import-templates",
        "delete-template"
      ]
    },
    "OwnerLibraryCloudProvenance": {
      "description": "Exact remote identity of a Cloud document staged for local review. It is\nevidence bound to one review, never authority to send or apply data.",
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "accountId": {
          "type": "string"
        },
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "accountId",
        "documentId",
        "revision",
        "sha256"
      ]
    },
    "OwnerLibraryRecord": {
      "type": "object",
      "properties": {
        "intent": {
          "$ref": "#/$defs/OwnerLibraryIntent"
        },
        "outcome": {
          "$ref": "#/$defs/OwnerLibraryOutcome"
        },
        "receipt": {
          "anyOf": [
            {
              "$ref": "#/$defs/OwnerLibraryReceipt"
            },
            {
              "type": "null"
            }
          ]
        },
        "errorCode": {
          "type": [
            "string",
            "null"
          ]
        },
        "recordedAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "additionalProperties": false,
      "required": [
        "intent",
        "outcome",
        "recordedAt"
      ]
    },
    "OwnerLibraryOutcome": {
      "type": "string",
      "enum": [
        "succeeded",
        "rejected",
        "reviewed-unknown"
      ]
    },
    "OwnerLibraryReceipt": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "string"
        },
        "catalogDigest": {
          "type": "string"
        },
        "definitionDigest": {
          "type": "string"
        },
        "versionsDigest": {
          "type": "string"
        },
        "affectedResources": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "revision",
        "catalogDigest",
        "definitionDigest",
        "versionsDigest",
        "affectedResources"
      ]
    },
    "OwnerLibraryAcknowledgement": {
      "type": "object",
      "properties": {
        "value": {
          "$ref": "#/$defs/OwnerLibraryReceipt"
        },
        "resourceVersions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ResourceVersion"
          }
        },
        "command": {
          "$ref": "#/$defs/CommandReceipt"
        },
        "hostInstanceId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "value",
        "resourceVersions",
        "command",
        "hostInstanceId"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "CommandReceipt": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "state": {
          "$ref": "#/$defs/CommandState"
        },
        "resource": {
          "anyOf": [
            {
              "$ref": "#/$defs/CommandResource"
            },
            {
              "type": "null"
            }
          ]
        },
        "committedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        }
      },
      "required": [
        "commandId",
        "state"
      ]
    },
    "CommandState": {
      "type": "string",
      "enum": [
        "accepted",
        "running",
        "succeeded",
        "failed",
        "unknown"
      ]
    },
    "CommandResource": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id",
        "scope"
      ]
    }
  }
}
```

:::

### automation.library.sync.now {#rpc-automation-library-sync-now}

Descripción del contrato:

```text
Synchronize the Owner automation library with Cloud now
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.library.sync.replace_unreadable {#rpc-automation-library-sync-replace-unreadable}

Descripción del contrato:

```text
Replace an unreadable Cloud library record with this device's library
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OwnerLibraryEmpty",
  "type": "object",
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.list {#rpc-automation-list}

Descripción del contrato:

```text
Behavior events and actions (kind: event, action, all)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationListParams",
  "type": "object",
  "properties": {
    "kind": {
      "description": "`event`, `action`, or `all` (default).",
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationListResult",
  "type": "object",
  "properties": {
    "events": {
      "type": "array",
      "items": true
    },
    "actions": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "events",
    "actions"
  ]
}
```

:::

### automation.manifest.get {#rpc-automation-manifest-get}

Descripción del contrato:

```text
Owner-only exact definition and delegated effect manifest preview; never approval
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationManifestParams",
  "description": "A saved definition only; caller JSON cannot provide authority or a candidate.",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.match {#rpc-automation-match}

Descripción del contrato:

```text
Explains which enabled event rules would match a candidate envelope, without executing anything: no actions, no cooldowns, no fired event
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationMatchParams",
  "type": "object",
  "properties": {
    "event": {
      "description": "Candidate envelope to explain matching for. Must carry a `type`;\nchat command fields are re-derived from `data.comment` exactly like\nthe live pipeline does."
    }
  },
  "required": [
    "event"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.nodes.list {#rpc-automation-nodes-list}

Descripción del contrato:

```text
Built-in node catalog for the workflow graph editor
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationNodesResult",
  "type": "object",
  "properties": {
    "nodes": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "nodes"
  ]
}
```

:::

### automation.review {#rpc-automation-review}

Descripción del contrato:

```text
Owner-only atomic definition, provenance and dependency review
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationReviewResult",
  "type": "object",
  "properties": {
    "kind": {
      "$ref": "#/$defs/AutomationKind"
    },
    "id": {
      "type": "string"
    },
    "record": true,
    "provenance": {
      "anyOf": [
        {
          "$ref": "#/$defs/AutomationReviewProvenance"
        },
        {
          "type": "null"
        }
      ]
    },
    "dependencies": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/AutomationReviewDependency"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id",
    "dependencies"
  ],
  "$defs": {
    "AutomationKind": {
      "description": "Behavior record family. The storage table is a closed allowlist: table\nnames are never derived from caller input.",
      "type": "string",
      "enum": [
        "event",
        "action"
      ]
    },
    "AutomationReviewProvenance": {
      "type": "object",
      "properties": {
        "authority": {
          "$ref": "#/$defs/AutomationReviewAuthority"
        },
        "generation": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "authority",
        "generation"
      ]
    },
    "AutomationReviewAuthority": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "owner"
            }
          },
          "required": [
            "kind"
          ],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "delegated"
            },
            "principalId": {
              "type": "string"
            },
            "sessionId": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "kind",
            "principalId",
            "sessionId"
          ]
        }
      ]
    },
    "AutomationReviewDependency": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "record": true,
        "provenance": {
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationReviewProvenance"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "id"
      ]
    }
  }
}
```

:::

### automation.runs {#rpc-automation-runs}

Descripción del contrato:

```text
Recent behavior execution runs
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationRunsResult",
  "type": "object",
  "properties": {
    "runs": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "runs"
  ]
}
```

:::

### automation.script.analyze {#rpc-automation-script-analyze}

Descripción del contrato:

```text
Validates an automation script and returns diagnostics
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationScriptParams",
  "type": "object",
  "properties": {
    "nodeId": {
      "type": "string"
    },
    "source": {
      "type": "string"
    },
    "offset": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0,
      "default": null
    },
    "eventType": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "nodeId",
    "source"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ScriptAnalysisResult",
  "type": "object",
  "properties": {
    "nodeId": {
      "type": "string"
    },
    "source": {
      "type": "string"
    },
    "diagnostics": {
      "type": "array",
      "items": true
    },
    "completions": {
      "type": "array",
      "items": true
    },
    "hover": true
  },
  "required": [
    "nodeId",
    "source",
    "diagnostics",
    "completions"
  ]
}
```

:::

### automation.set_enablement {#rpc-automation-set-enablement}

Descripción del contrato:

```text
Atomic owner bulk enablement across behavior families
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"exclusive-transition","durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationSetEnablementParams",
  "type": "object",
  "properties": {
    "updates": {
      "description": "Batch of enable/disable updates (at most 512).",
      "type": "array",
      "items": {
        "$ref": "#/$defs/AutomationEnablementUpdate"
      }
    }
  },
  "required": [
    "updates"
  ],
  "$defs": {
    "AutomationEnablementUpdate": {
      "description": "One record in a bulk enablement pass.",
      "type": "object",
      "properties": {
        "kind": {
          "description": "`event` or `action`.",
          "type": "string"
        },
        "id": {
          "description": "Record id.",
          "type": "string"
        },
        "enabled": {
          "description": "Desired enabled state.",
          "type": "boolean"
        }
      },
      "required": [
        "kind",
        "id",
        "enabled"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationSetEnablementResult",
  "description": "Outcome of one bulk enablement pass: applied count plus\nthe records that were already gone.",
  "type": "object",
  "properties": {
    "updated": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "missing": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/AutomationEnablementMiss"
      }
    }
  },
  "required": [
    "updated",
    "missing"
  ],
  "$defs": {
    "AutomationEnablementMiss": {
      "description": "One record that no longer exists, reported by the bulk\nenablement pass so callers can prune it from their packs.",
      "type": "object",
      "properties": {
        "kind": {
          "description": "`event` or `action`.",
          "type": "string"
        },
        "id": {
          "description": "Record id that no longer exists.",
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id"
      ]
    }
  }
}
```

:::

### automation.snapshot {#rpc-automation-snapshot}

Descripción del contrato:

```text
Merged owner behavior snapshot and runtime catalog
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.source.get {#rpc-automation-source-get}

Descripción del contrato:

```text
Reads an explicitly shared automation definition
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationGetParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.test {#rpc-automation-test}

Descripción del contrato:

```text
Dry-runs a saved (id) or inline (record) event or action
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationTestParams",
  "type": "object",
  "properties": {
    "id": {
      "description": "Test a saved record by id...",
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "record": {
      "description": "...or an inline record. One of the two is required.",
      "default": null
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "trigger": {
      "description": "Sample trigger for inline action tests (default `tiktok.chat`).",
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "event": {
      "description": "Optional custom event envelope to dry-run the record against.",
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### automation.update {#rpc-automation-update}

Descripción del contrato:

```text
Replaces a behavior event or action (must already exist)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AutomationUpdateParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "kind": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "record": true
  },
  "required": [
    "id",
    "record"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### bundles.assets.delete {#rpc-bundles-assets-delete}

Descripción del contrato:

```text
Deletes a Cloud image; conflict while an overlay still uses it; needs media.operations delete
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AssetIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudDeleted",
  "description": "Acknowledgement of a Cloud delete (`{\"id\", \"deleted\": true}`).",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "deleted"
  ]
}
```

:::

### bundles.assets.list {#rpc-bundles-assets-list}

Descripción del contrato:

```text
Lists the owner's Cloud images, newest first; needs media.operations list
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudPageQuery",
  "description": "Paging for the owner's assets and overlays. Cursors come only from the\nprevious page's `nextCursor`.",
  "type": "object",
  "properties": {
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "description": "1 to 50; the Cloud default (50) when absent.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudAssetPage",
  "description": "One page of the owner's assets, newest first.",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CloudAsset"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "CloudAsset": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        },
        "mime": {
          "type": "string"
        },
        "width": {
          "type": "integer",
          "format": "int64"
        },
        "height": {
          "type": "integer",
          "format": "int64"
        },
        "size": {
          "type": "integer",
          "format": "int64"
        },
        "createdAt": {
          "description": "RFC 3339. Absent on a Cloud that predates asset listing.",
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "label": {
          "description": "Owner-chosen name, 1 to 120 characters. Absent when none is set.",
          "type": [
            "string",
            "null"
          ],
          "default": null
        }
      },
      "required": [
        "id",
        "sha256",
        "mime",
        "width",
        "height",
        "size"
      ]
    }
  }
}
```

:::

### bundles.assets.setLabel {#rpc-bundles-assets-set-label}

Descripción del contrato:

```text
Renames a Cloud image, or clears its label with null; needs media.operations rename
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AssetSetLabelParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "label": {
      "description": "The key is required. `null` clears the label; otherwise 1 to 120\ncharacters after trimming.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudAsset",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "sha256": {
      "type": "string"
    },
    "mime": {
      "type": "string"
    },
    "width": {
      "type": "integer",
      "format": "int64"
    },
    "height": {
      "type": "integer",
      "format": "int64"
    },
    "size": {
      "type": "integer",
      "format": "int64"
    },
    "createdAt": {
      "description": "RFC 3339. Absent on a Cloud that predates asset listing.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "label": {
      "description": "Owner-chosen name, 1 to 120 characters. Absent when none is set.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id",
    "sha256",
    "mime",
    "width",
    "height",
    "size"
  ]
}
```

:::

### bundles.assets.upload {#rpc-bundles-assets-upload}

Descripción del contrato:

```text
Uploads a PNG, JPEG or WebP image to the owner's Cloud asset store
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AssetUploadParams",
  "type": "object",
  "properties": {
    "dataBase64": {
      "description": "Standard base64 of raw PNG, JPEG or WebP bytes, at most 512 KiB decoded.",
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "dataBase64"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudAsset",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "sha256": {
      "type": "string"
    },
    "mime": {
      "type": "string"
    },
    "width": {
      "type": "integer",
      "format": "int64"
    },
    "height": {
      "type": "integer",
      "format": "int64"
    },
    "size": {
      "type": "integer",
      "format": "int64"
    },
    "createdAt": {
      "description": "RFC 3339. Absent on a Cloud that predates asset listing.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "label": {
      "description": "Owner-chosen name, 1 to 120 characters. Absent when none is set.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "id",
    "sha256",
    "mime",
    "width",
    "height",
    "size"
  ]
}
```

:::

### bundles.overlays.create {#rpc-bundles-overlays-create}

Descripción del contrato:

```text
Creates a private overlay from a schema version 1 document
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayCreateParams",
  "type": "object",
  "properties": {
    "document": true
  },
  "additionalProperties": false,
  "required": [
    "document"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayWriteResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "revision",
    "status"
  ]
}
```

:::

### bundles.overlays.delete {#rpc-bundles-overlays-delete}

Descripción del contrato:

```text
Deletes an overlay and all its revisions; conflict while a package pins it; needs overlays.operations delete
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudDeleted",
  "description": "Acknowledgement of a Cloud delete (`{\"id\", \"deleted\": true}`).",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "deleted"
  ]
}
```

:::

### bundles.overlays.list {#rpc-bundles-overlays-list}

Descripción del contrato:

```text
Lists the owner's overlays without their documents; needs overlays.operations list
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudPageQuery",
  "description": "Paging for the owner's assets and overlays. Cursors come only from the\nprevious page's `nextCursor`.",
  "type": "object",
  "properties": {
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "description": "1 to 50; the Cloud default (50) when absent.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayPage",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OverlaySummary"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "OverlaySummary": {
      "description": "Overlay list entry. It never carries the document.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "type": "string"
        },
        "name": {
          "description": "The document title (the overlay schema has no separate name).",
          "type": "string"
        },
        "revision": {
          "description": "Current revision.",
          "type": "integer",
          "format": "int64"
        },
        "status": {
          "type": "string"
        },
        "createdAt": {
          "type": "string"
        },
        "updatedAt": {
          "description": "When the current revision was written.",
          "type": "string"
        },
        "elementCount": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "id",
        "kind",
        "name",
        "revision",
        "status",
        "createdAt",
        "updatedAt",
        "elementCount"
      ]
    }
  }
}
```

:::

### bundles.overlays.publicRead {#rpc-bundles-overlays-public-read}

Descripción del contrato:

```text
Reads one published overlay from the public catalog (review-gated), owned or not
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayPublicReadParams",
  "description": "Reads a *published* overlay (review-gated public catalog), owned or not.",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "description": "A published revision number; the current public revision when absent.",
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRecord",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    },
    "schemaVersion": {
      "type": "integer",
      "format": "int64"
    },
    "document": true
  },
  "required": [
    "id",
    "revision",
    "status",
    "schemaVersion",
    "document"
  ]
}
```

:::

### bundles.overlays.read {#rpc-bundles-overlays-read}

Descripción del contrato:

```text
Reads one owned overlay with its document
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRecord",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    },
    "schemaVersion": {
      "type": "integer",
      "format": "int64"
    },
    "document": true
  },
  "required": [
    "id",
    "revision",
    "status",
    "schemaVersion",
    "document"
  ]
}
```

:::

### bundles.overlays.revise {#rpc-bundles-overlays-revise}

Descripción del contrato:

```text
Publishes a new overlay revision; requires the current revision
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayReviseParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "document": true,
    "expectedRevision": {
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "id",
    "document",
    "expectedRevision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayWriteResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "revision",
    "status"
  ]
}
```

:::

### bundles.overlays.revision {#rpc-bundles-overlays-revision}

Descripción del contrato:

```text
Reads one stored overlay revision with its document; needs overlays.operations revision
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRevisionParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "description": "Positive revision number.",
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "id",
    "revision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRevisionRecord",
  "description": "One stored overlay revision with its document.",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    },
    "schemaVersion": {
      "type": "integer",
      "format": "int64"
    },
    "sha256": {
      "type": "string"
    },
    "createdAt": {
      "type": "string"
    },
    "current": {
      "type": "boolean"
    },
    "document": true
  },
  "required": [
    "id",
    "revision",
    "status",
    "schemaVersion",
    "sha256",
    "createdAt",
    "current",
    "document"
  ]
}
```

:::

### bundles.overlays.revisions {#rpc-bundles-overlays-revisions}

Descripción del contrato:

```text
Lists the revisions of one overlay, newest first; needs overlays.operations revisions
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRevisionsQuery",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OverlayRevisionPage",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "currentRevision": {
      "type": "integer",
      "format": "int64"
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OverlayRevisionSummary"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "id",
    "currentRevision",
    "items"
  ],
  "$defs": {
    "OverlayRevisionSummary": {
      "type": "object",
      "properties": {
        "revision": {
          "type": "integer",
          "format": "int64"
        },
        "status": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        },
        "createdAt": {
          "type": "string"
        },
        "current": {
          "type": "boolean"
        }
      },
      "required": [
        "revision",
        "status",
        "name",
        "sha256",
        "createdAt",
        "current"
      ]
    }
  }
}
```

:::

### bundles.packages.create {#rpc-bundles-packages-create}

Descripción del contrato:

```text
Creates a package that pins plugin versions and document revisions
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageCreateParams",
  "type": "object",
  "properties": {
    "title": {
      "type": "string"
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PackageItemParams"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "title",
    "items"
  ],
  "$defs": {
    "PackageItemParams": {
      "type": "object",
      "properties": {
        "kind": {
          "description": "`plugin`, `template`, `profile` or `overlay`.",
          "type": "string"
        },
        "id": {
          "type": "string"
        },
        "version": {
          "description": "Required for plugins: the pinned semantic version.",
          "type": [
            "string",
            "null"
          ]
        },
        "revision": {
          "description": "Required for templates, profiles and overlays: the pinned revision.",
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        },
        "required": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "required"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageCreated",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    },
    "packageVersion": {
      "type": "integer",
      "format": "int64"
    }
  },
  "required": [
    "id",
    "revision",
    "status",
    "packageVersion"
  ]
}
```

:::

### bundles.packages.delete {#rpc-bundles-packages-delete}

Descripción del contrato:

```text
Deletes a package, which releases the overlays it pinned; needs packages.operations delete
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudDeleted",
  "description": "Acknowledgement of a Cloud delete (`{\"id\", \"deleted\": true}`).",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "deleted"
  ]
}
```

:::

### bundles.packages.preflight {#rpc-bundles-packages-preflight}

Descripción del contrato:

```text
Reports what applying a package needs; applies nothing
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackagePreflight",
  "type": "object",
  "properties": {
    "packageVersion": {
      "type": "integer",
      "format": "int64"
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PreflightItem"
      }
    },
    "blocking": {
      "type": "array",
      "items": true
    },
    "canApply": {
      "type": "boolean"
    },
    "applyMode": {
      "type": "string"
    },
    "requiresScriptReview": {
      "description": "At least one pinned overlay is scripted and needs code review.",
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "packageVersion",
    "items",
    "blocking",
    "canApply",
    "applyMode"
  ],
  "$defs": {
    "PreflightItem": {
      "type": "object",
      "properties": {
        "kind": {
          "type": "string"
        },
        "id": {
          "type": "string"
        },
        "version": {
          "type": [
            "string",
            "null"
          ]
        },
        "revision": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        },
        "required": {
          "type": "boolean"
        },
        "status": {
          "description": "`ready`, `missing`, `notInstallable`, `revisionChanged` or `noActiveGeneration`.",
          "type": "string"
        },
        "permissions": {
          "description": "`reviewRequired` for plugins (the host consent step shows them),\n`scriptReviewRequired` for a scripted overlay, or `none`.",
          "type": "string"
        },
        "hasScript": {
          "description": "Overlay carries a `<script setup>` block. Absent on older Clouds.",
          "type": "boolean",
          "default": false
        }
      },
      "required": [
        "kind",
        "id",
        "required",
        "status",
        "permissions"
      ]
    }
  }
}
```

:::

### bundles.packages.read {#rpc-bundles-packages-read}

Descripción del contrato:

```text
Reads one owned package
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageRecord",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "document": true
  },
  "required": [
    "id",
    "revision",
    "document"
  ]
}
```

:::

### catalog.fork {#rpc-catalog-fork}

Descripción del contrato:

```text
Copies a public template or profile into the signed-in owner's library as a private draft; needs library.fork
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CatalogForkParams",
  "description": "Fork a document that is visible in the public catalog.",
  "type": "object",
  "properties": {
    "id": {
      "description": "The public document id.",
      "type": "string"
    },
    "revision": {
      "description": "A revision that is still published; the current one when absent.",
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CatalogForkResult",
  "description": "A private draft created by forking a public template or profile.",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "status": {
      "type": "string"
    },
    "forkOf": {
      "$ref": "#/$defs/CatalogForkOrigin"
    }
  },
  "required": [
    "id",
    "revision",
    "status",
    "forkOf"
  ],
  "$defs": {
    "CatalogForkOrigin": {
      "description": "Where a forked document came from (row metadata, not part of the document).",
      "type": "object",
      "properties": {
        "documentId": {
          "type": "string"
        },
        "revision": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "documentId",
        "revision"
      ]
    }
  }
}
```

:::

### catalog.item {#rpc-catalog-item}

Descripción del contrato:

```text
Reads one unified catalog item; installation still requires the signed release
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogItemQuery",
  "type": "object",
  "properties": {
    "kind": {
      "type": "string"
    },
    "id": {
      "type": "string"
    },
    "target": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### catalog.items {#rpc-catalog-items}

Descripción del contrato:

```text
Reads one bounded page of the unified catalog (plugins, templates, profiles); presentation only
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogItemsQuery",
  "description": "Unified catalog query (v3). `kind` is restricted to the three served kinds.",
  "type": "object",
  "properties": {
    "query": {
      "type": "string",
      "default": ""
    },
    "kind": {
      "type": [
        "string",
        "null"
      ]
    },
    "target": {
      "type": [
        "string",
        "null"
      ]
    },
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogItemPage",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": true
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "dataState": {
      "description": "`ready` or `noActiveGeneration` (no plugin generation is published yet,\nwhich is an empty registry and not an outage). Absent when the Cloud\ndoes not announce it or announces a value this host does not know.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "items"
  ]
}
```

:::

### catalog.mine {#rpc-catalog-mine}

Descripción del contrato:

```text
Lists the signed-in owner's templates and profiles in any status (Míos)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LibraryItemsQuery",
  "type": "object",
  "properties": {
    "query": {
      "type": "string",
      "default": ""
    },
    "kind": {
      "description": "`template` or `profile`. Plugins are not library documents.",
      "type": [
        "string",
        "null"
      ]
    },
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LibraryItemPage",
  "type": "object",
  "properties": {
    "items": {
      "description": "Same item shape as the public catalog, in any publication status.",
      "type": "array",
      "items": true
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "items"
  ]
}
```

:::

### cloud.backup.create {#rpc-cloud-backup-create}

Descripción del contrato:

```text
Creates a portable, versioned backup of all Cloud-owned data
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.backup.createNamed {#rpc-cloud-backup-create-named}

Descripción del contrato:

```text
Stores a backup in the cloud under a name: the given manifest, or a snapshot of the account
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupNameParams",
  "type": "object",
  "properties": {
    "name": {
      "type": "string"
    },
    "manifest": {
      "description": "A local backup file to store as-is; omitted to snapshot the account."
    }
  },
  "additionalProperties": false,
  "required": [
    "name"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "StoredBackupView",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "createdAt": {
      "type": "string"
    },
    "sizeBytes": {
      "type": "integer",
      "format": "int64"
    },
    "workspaceSync": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "library": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "mediaLibrary": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "assets": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "name",
    "createdAt",
    "sizeBytes",
    "workspaceSync",
    "library",
    "mediaLibrary",
    "assets"
  ]
}
```

:::

### cloud.backup.delete {#rpc-cloud-backup-delete}

Descripción del contrato:

```text
Deletes one stored backup
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.backup.get {#rpc-cloud-backup-get}

Descripción del contrato:

```text
Downloads one stored backup manifest
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.backup.list {#rpc-cloud-backup-list}

Descripción del contrato:

```text
Lists backups stored in the cloud for this account
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Array_of_StoredBackupView",
  "type": "array",
  "items": {
    "$ref": "#/$defs/StoredBackupView"
  },
  "$defs": {
    "StoredBackupView": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "createdAt": {
          "type": "string"
        },
        "sizeBytes": {
          "type": "integer",
          "format": "int64"
        },
        "workspaceSync": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "library": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "mediaLibrary": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "assets": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "name",
        "createdAt",
        "sizeBytes",
        "workspaceSync",
        "library",
        "mediaLibrary",
        "assets"
      ]
    }
  }
}
```

:::

### cloud.backup.preview {#rpc-cloud-backup-preview}

Descripción del contrato:

```text
Summarizes what a backup restore would import without changing anything
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupRestoreParams",
  "type": "object",
  "properties": {
    "manifest": true,
    "mode": {
      "type": "string",
      "default": "replace"
    },
    "dryRun": {
      "type": "boolean",
      "default": false
    }
  },
  "additionalProperties": false,
  "required": [
    "manifest"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.backup.restore {#rpc-cloud-backup-restore}

Descripción del contrato:

```text
Restores a backup manifest on this device
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupRestoreParams",
  "type": "object",
  "properties": {
    "manifest": true,
    "mode": {
      "type": "string",
      "default": "replace"
    },
    "dryRun": {
      "type": "boolean",
      "default": false
    }
  },
  "additionalProperties": false,
  "required": [
    "manifest"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.backup.restoreStored {#rpc-cloud-backup-restore-stored}

Descripción del contrato:

```text
Previews or restores a backup stored in the cloud
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudBackupStoredRestoreParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "mode": {
      "type": "string",
      "default": "replace"
    },
    "dryRun": {
      "type": "boolean",
      "default": false
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### cloud.login.begin {#rpc-cloud-login-begin}

Descripción del contrato:

```text
Starts the system-browser login and returns the URL to open
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginOperationParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginUrlResult",
  "type": "object",
  "properties": {
    "browserUrl": {
      "type": "string"
    }
  },
  "required": [
    "browserUrl"
  ]
}
```

:::

### cloud.login.cancel {#rpc-cloud-login-cancel}

Descripción del contrato:

```text
Aborts an in-progress login and drops its secrets
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginOperationParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloud.login.code.resend {#rpc-cloud-login-code-resend}

Descripción del contrato:

```text
Relays the login code to connected devices again
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginOperationParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LoginCodeStatus",
  "description": "Nonsecret progress of a device-relayed login code.",
  "type": "object",
  "properties": {
    "email": {
      "type": "string"
    },
    "expiresAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "delivered": {
      "description": "Connected devices the code was relayed to; zero means no remote control.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "requiresOauth": {
      "description": "The account has no Cloud identity: OAuth is required instead of a code.",
      "type": "boolean"
    }
  },
  "required": [
    "email",
    "expiresAt",
    "delivered",
    "requiresOauth"
  ]
}
```

:::

### cloud.login.code.send {#rpc-cloud-login-code-send}

Descripción del contrato:

```text
Sends a short-lived login code to connected devices (OAuth if no account)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginCodeParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "email": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "email"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LoginCodeStatus",
  "description": "Nonsecret progress of a device-relayed login code.",
  "type": "object",
  "properties": {
    "email": {
      "type": "string"
    },
    "expiresAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "delivered": {
      "description": "Connected devices the code was relayed to; zero means no remote control.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "requiresOauth": {
      "description": "The account has no Cloud identity: OAuth is required instead of a code.",
      "type": "boolean"
    }
  },
  "required": [
    "email",
    "expiresAt",
    "delivered",
    "requiresOauth"
  ]
}
```

:::

### cloud.login.code.submit {#rpc-cloud-login-code-submit}

Descripción del contrato:

```text
Redeems a relayed login code without exposing any credential
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginCodeSubmitParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "code": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "code"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloud.login.complete {#rpc-cloud-login-complete}

Descripción del contrato:

```text
Waits for the browser callback, redeems it, and signs in
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginOperationParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloud.login.open {#rpc-cloud-login-open}

Descripción del contrato:

```text
Opens the pending login URL in the system browser
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginOperationParams",
  "type": "object",
  "properties": {
    "operationId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### cloud.login.reserve {#rpc-cloud-login-reserve}

Descripción del contrato:

```text
Reserves a correlated login operation without starting a callback
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLoginReservationResult",
  "type": "object",
  "properties": {
    "operationId": {
      "type": "string"
    }
  },
  "required": [
    "operationId"
  ]
}
```

:::

### cloud.logout {#rpc-cloud-logout}

Descripción del contrato:

```text
Revokes the server session and wipes local credentials
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloud.plan.get {#rpc-cloud-plan-get}

Descripción del contrato:

```text
Shows the Cloud plan, its ceilings and the current storage usage
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AccountPlanView",
  "description": "The plan, its ceilings and the current usage (nonsecret).",
  "type": "object",
  "properties": {
    "plan": {
      "type": "string"
    },
    "limits": {
      "$ref": "#/$defs/PlanLimitsView"
    },
    "usage": {
      "$ref": "#/$defs/PlanUsageView"
    }
  },
  "required": [
    "plan",
    "limits",
    "usage"
  ],
  "$defs": {
    "PlanLimitsView": {
      "description": "Plan ceilings of the signed-in account (nonsecret).",
      "type": "object",
      "properties": {
        "maxRecords": {
          "type": "integer",
          "format": "int64"
        },
        "maxBytes": {
          "type": "integer",
          "format": "int64"
        },
        "maxAssets": {
          "type": "integer",
          "format": "int64"
        },
        "maxAssetsBytes": {
          "type": "integer",
          "format": "int64"
        },
        "maxOverlays": {
          "type": "integer",
          "format": "int64"
        },
        "maxOverlayBytes": {
          "type": "integer",
          "format": "int64"
        },
        "maxBackups": {
          "type": "integer",
          "format": "int64"
        },
        "maxBackupBytes": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "maxRecords",
        "maxBytes",
        "maxAssets",
        "maxAssetsBytes",
        "maxOverlays",
        "maxOverlayBytes",
        "maxBackups",
        "maxBackupBytes"
      ]
    },
    "PlanUsageView": {
      "description": "Current storage usage of the signed-in account (nonsecret).",
      "type": "object",
      "properties": {
        "records": {
          "type": "integer",
          "format": "int64"
        },
        "recordBytes": {
          "type": "integer",
          "format": "int64"
        },
        "assets": {
          "type": "integer",
          "format": "int64"
        },
        "assetBytes": {
          "type": "integer",
          "format": "int64"
        },
        "overlays": {
          "type": "integer",
          "format": "int64"
        },
        "overlayBytes": {
          "type": "integer",
          "format": "int64"
        },
        "backups": {
          "type": "integer",
          "format": "int64"
        },
        "backupBytes": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "records",
        "recordBytes",
        "assets",
        "assetBytes",
        "overlays",
        "overlayBytes",
        "backups",
        "backupBytes"
      ]
    }
  }
}
```

:::

### cloud.restore {#rpc-cloud-restore}

Descripción del contrato:

```text
Reconnects from the OS credential store after a restart
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloud.status {#rpc-cloud-status}

Descripción del contrato:

```text
Shows the Cloud account state without exposing any credentials
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudStatusResult",
  "description": "Everything the frontend may show. No tokens, ever.",
  "type": "object",
  "properties": {
    "origin": {
      "type": [
        "string",
        "null"
      ]
    },
    "state": {
      "$ref": "#/$defs/AccountState"
    },
    "loginOperationId": {
      "description": "Opaque identifier for the currently observed login attempt. It binds\ncancellation to that attempt and is not a bearer/session credential.",
      "type": [
        "string",
        "null"
      ]
    },
    "accountId": {
      "type": [
        "string",
        "null"
      ]
    },
    "email": {
      "description": "Verified account email from `/me`, when the sign-in resolved it.\nBest-effort: a signed-in status without an email is still valid.",
      "type": [
        "string",
        "null"
      ]
    },
    "displayName": {
      "description": "Verified display name from `/me`, when the provider supplies one.",
      "type": [
        "string",
        "null"
      ]
    },
    "persistence": {
      "$ref": "#/$defs/Persistence"
    },
    "loginCode": {
      "description": "Nonsecret state of a login-code attempt: the email and expiry the UI\nneeds to show. Never a code or a token.",
      "anyOf": [
        {
          "$ref": "#/$defs/LoginCodeStatus"
        },
        {
          "type": "null"
        }
      ]
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "persistence"
  ],
  "$defs": {
    "AccountState": {
      "type": "string",
      "enum": [
        "unconfigured",
        "signed-out",
        "signing-in",
        "signed-in"
      ]
    },
    "Persistence": {
      "oneOf": [
        {
          "description": "Tokens persist across restarts in the OS credential store.",
          "type": "string",
          "const": "keychain"
        },
        {
          "description": "Tokens live in process memory only; a restart signs out. This is\nreported, never a silent fallback to a file.",
          "type": "string",
          "const": "memory-only"
        }
      ]
    },
    "LoginCodeStatus": {
      "description": "Nonsecret progress of a device-relayed login code.",
      "type": "object",
      "properties": {
        "email": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "delivered": {
          "description": "Connected devices the code was relayed to; zero means no remote control.",
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "requiresOauth": {
          "description": "The account has no Cloud identity: OAuth is required instead of a code.",
          "type": "boolean"
        }
      },
      "required": [
        "email",
        "expiresAt",
        "delivered",
        "requiresOauth"
      ]
    }
  }
}
```

:::

### cloudLibrary.list {#rpc-cloud-library-list}

Descripción del contrato:

```text
Lists published or private Cloud documents without importing them
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLibraryQuery",
  "type": "object",
  "properties": {
    "scope": {
      "$ref": "#/$defs/CloudLibraryScope"
    },
    "kind": {
      "anyOf": [
        {
          "$ref": "#/$defs/CloudLibraryKind"
        },
        {
          "type": "null"
        }
      ]
    },
    "query": {
      "type": [
        "string",
        "null"
      ]
    },
    "after": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "scope"
  ],
  "$defs": {
    "CloudLibraryScope": {
      "type": "string",
      "enum": [
        "public",
        "mine"
      ]
    },
    "CloudLibraryKind": {
      "type": "string",
      "enum": [
        "template",
        "profile"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLibraryPage",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CloudLibraryDocumentMeta"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "items"
  ],
  "$defs": {
    "CloudLibraryDocumentMeta": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/CloudLibraryKind"
        },
        "slug": {
          "type": "string"
        },
        "revision": {
          "description": "Exact decimal string; never a JavaScript number.",
          "type": "string"
        },
        "title": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        },
        "status": {
          "$ref": "#/$defs/CloudLibraryStatus"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "kind",
        "slug",
        "revision",
        "title",
        "sha256",
        "status"
      ]
    },
    "CloudLibraryKind": {
      "type": "string",
      "enum": [
        "template",
        "profile"
      ]
    },
    "CloudLibraryStatus": {
      "type": "string",
      "enum": [
        "draft",
        "pending",
        "published",
        "rejected",
        "withdrawn"
      ]
    }
  }
}
```

:::

### cloudLibrary.read {#rpc-cloud-library-read}

Descripción del contrato:

```text
Reads a Cloud document revision without importing it
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLibraryRead",
  "type": "object",
  "properties": {
    "scope": {
      "$ref": "#/$defs/CloudLibraryScope"
    },
    "id": {
      "type": "string"
    },
    "revision": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "scope",
    "id"
  ],
  "$defs": {
    "CloudLibraryScope": {
      "type": "string",
      "enum": [
        "public",
        "mine"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudLibraryDocument",
  "type": "object",
  "properties": {
    "meta": {
      "$ref": "#/$defs/CloudLibraryDocumentMeta"
    },
    "document": true
  },
  "additionalProperties": false,
  "required": [
    "meta",
    "document"
  ],
  "$defs": {
    "CloudLibraryDocumentMeta": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/CloudLibraryKind"
        },
        "slug": {
          "type": "string"
        },
        "revision": {
          "description": "Exact decimal string; never a JavaScript number.",
          "type": "string"
        },
        "title": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        },
        "status": {
          "$ref": "#/$defs/CloudLibraryStatus"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "kind",
        "slug",
        "revision",
        "title",
        "sha256",
        "status"
      ]
    },
    "CloudLibraryKind": {
      "type": "string",
      "enum": [
        "template",
        "profile"
      ]
    },
    "CloudLibraryStatus": {
      "type": "string",
      "enum": [
        "draft",
        "pending",
        "published",
        "rejected",
        "withdrawn"
      ]
    }
  }
}
```

:::

### collaboration.audit.list {#rpc-collaboration-audit-list}

Descripción del contrato:

```text
Returns a bounded redacted collaboration audit page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AuditQuery",
  "type": "object",
  "properties": {
    "after": {
      "type": "integer",
      "format": "int64",
      "default": 0
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AuditResult",
  "type": "object",
  "properties": {
    "entries": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/AuditEntry"
      }
    },
    "nextAfter": {
      "type": "integer",
      "format": "int64"
    }
  },
  "required": [
    "entries",
    "nextAfter"
  ],
  "$defs": {
    "AuditEntry": {
      "type": "object",
      "properties": {
        "cursor": {
          "type": "integer",
          "format": "int64"
        },
        "timestamp": {
          "type": "integer",
          "format": "int64"
        },
        "principalId": {
          "type": "string"
        },
        "action": {
          "type": "string"
        },
        "resourceId": {
          "type": "string"
        },
        "outcome": {
          "type": "string"
        },
        "details": {
          "anyOf": [
            {
              "$ref": "#/$defs/AuditRecord"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "cursor",
        "timestamp",
        "principalId",
        "action",
        "resourceId",
        "outcome"
      ]
    },
    "AuditRecord": {
      "type": "object",
      "properties": {
        "eventId": {
          "type": "string"
        },
        "timestamp": {
          "type": "integer",
          "format": "int64"
        },
        "principalId": {
          "type": "string"
        },
        "sessionId": {
          "type": "string"
        },
        "method": {
          "type": "string"
        },
        "resource": {
          "$ref": "#/$defs/CommandResource"
        },
        "commandId": {
          "type": [
            "string",
            "null"
          ]
        },
        "beforeRevision": {
          "type": "string"
        },
        "afterRevision": {
          "type": "string"
        },
        "resultCode": {
          "type": "string"
        },
        "correlationId": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "eventId",
        "timestamp",
        "principalId",
        "sessionId",
        "method",
        "resource",
        "beforeRevision",
        "afterRevision",
        "resultCode",
        "correlationId"
      ]
    },
    "CommandResource": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id",
        "scope"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    }
  }
}
```

:::

### collaboration.commands.get {#rpc-collaboration-commands-get}

Descripción del contrato:

```text
Retrieves an authorized retained command outcome without executing it
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CommandGet",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "principalId": {
      "description": "Only the local owner can select another principal.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "commandId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CommandOutcome",
  "type": "object",
  "properties": {
    "principalId": {
      "type": "string"
    },
    "method": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "command": {
      "$ref": "#/$defs/CommandReceipt"
    },
    "result": true,
    "resourceVersions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    }
  },
  "required": [
    "principalId",
    "method",
    "hostInstanceId",
    "command",
    "result",
    "resourceVersions"
  ],
  "$defs": {
    "CommandReceipt": {
      "type": "object",
      "properties": {
        "commandId": {
          "type": "string"
        },
        "state": {
          "$ref": "#/$defs/CommandState"
        },
        "resource": {
          "anyOf": [
            {
              "$ref": "#/$defs/CommandResource"
            },
            {
              "type": "null"
            }
          ]
        },
        "committedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        }
      },
      "required": [
        "commandId",
        "state"
      ]
    },
    "CommandState": {
      "type": "string",
      "enum": [
        "accepted",
        "running",
        "succeeded",
        "failed",
        "unknown"
      ]
    },
    "CommandResource": {
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        }
      },
      "required": [
        "kind",
        "id",
        "scope"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    }
  }
}
```

:::

### collaboration.configure {#rpc-collaboration-configure}

Descripción del contrato:

```text
Configures or disables authenticated remote collaboration
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ConfigureInput",
  "description": "Optional owner configuration CAS, kept separate from persisted settings.\nLegacy callers can keep sending the original bare Configuration object.",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "peer": {
      "anyOf": [
        {
          "$ref": "#/$defs/PeerConfiguration"
        },
        {
          "type": "null"
        }
      ]
    },
    "bindAddress": {
      "type": "string",
      "default": "127.0.0.1:8788"
    },
    "advertisedOrigin": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "allowedOrigins": {
      "type": "array",
      "uniqueItems": true,
      "items": {
        "type": "string"
      },
      "default": []
    },
    "tlsCertificate": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "tlsPrivateKey": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "tlsProxy": {
      "type": "boolean",
      "default": false
    },
    "limits": {
      "$ref": "#/$defs/RemoteLimits",
      "default": {
        "connections": 8,
        "connectionsPerPrincipal": 4,
        "frameBytes": 1048576,
        "paramsBytes": 262144,
        "pendingCalls": 32,
        "requestsPerSecond": 30,
        "requestBurst": 60,
        "commandIdsPerPrincipal": 100000
      }
    },
    "expectedRevision": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "enabled"
  ],
  "$defs": {
    "PeerConfiguration": {
      "type": "object",
      "properties": {
        "relayUrls": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "RemoteLimits": {
      "type": "object",
      "properties": {
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "connectionsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "frameBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "paramsBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "pendingCalls": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestsPerSecond": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestBurst": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "commandIdsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 100000
        }
      },
      "additionalProperties": false,
      "required": [
        "connections",
        "connectionsPerPrincipal",
        "frameBytes",
        "paramsBytes",
        "pendingCalls",
        "requestsPerSecond",
        "requestBurst"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Status",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "configuration": {
      "$ref": "#/$defs/Configuration"
    },
    "configurationRevision": {
      "type": "string"
    },
    "activeSessions": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "pendingRequests": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "gateway": {
      "$ref": "#/$defs/GatewayStatus"
    },
    "peerGateway": {
      "$ref": "#/$defs/PeerGatewayStatus",
      "default": {
        "available": false,
        "running": false,
        "connections": 0,
        "configurationRevision": null,
        "address": null,
        "lastError": null,
        "certificateFingerprint": null,
        "sessionConnections": {},
        "endpointId": null,
        "addresses": [],
        "relayUrls": []
      }
    }
  },
  "required": [
    "hostId",
    "hostInstanceId",
    "configuration",
    "configurationRevision",
    "activeSessions",
    "pendingRequests",
    "gateway"
  ],
  "$defs": {
    "Configuration": {
      "type": "object",
      "properties": {
        "enabled": {
          "type": "boolean"
        },
        "peer": {
          "anyOf": [
            {
              "$ref": "#/$defs/PeerConfiguration"
            },
            {
              "type": "null"
            }
          ]
        },
        "bindAddress": {
          "type": "string",
          "default": "127.0.0.1:8788"
        },
        "advertisedOrigin": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "allowedOrigins": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        },
        "tlsCertificate": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "tlsPrivateKey": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "tlsProxy": {
          "type": "boolean",
          "default": false
        },
        "limits": {
          "$ref": "#/$defs/RemoteLimits",
          "default": {
            "connections": 8,
            "connectionsPerPrincipal": 4,
            "frameBytes": 1048576,
            "paramsBytes": 262144,
            "pendingCalls": 32,
            "requestsPerSecond": 30,
            "requestBurst": 60,
            "commandIdsPerPrincipal": 100000
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "enabled"
      ]
    },
    "PeerConfiguration": {
      "type": "object",
      "properties": {
        "relayUrls": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "RemoteLimits": {
      "type": "object",
      "properties": {
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "connectionsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "frameBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "paramsBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "pendingCalls": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestsPerSecond": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestBurst": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "commandIdsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 100000
        }
      },
      "additionalProperties": false,
      "required": [
        "connections",
        "connectionsPerPrincipal",
        "frameBytes",
        "paramsBytes",
        "pendingCalls",
        "requestsPerSecond",
        "requestBurst"
      ]
    },
    "GatewayStatus": {
      "type": "object",
      "properties": {
        "available": {
          "type": "boolean"
        },
        "running": {
          "type": "boolean"
        },
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "configurationRevision": {
          "type": [
            "string",
            "null"
          ]
        },
        "address": {
          "type": [
            "string",
            "null"
          ]
        },
        "lastError": {
          "type": [
            "string",
            "null"
          ]
        },
        "certificateFingerprint": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "sessionConnections": {
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint32",
            "minimum": 0
          },
          "default": {}
        }
      },
      "required": [
        "available",
        "running",
        "connections"
      ]
    },
    "PeerGatewayStatus": {
      "type": "object",
      "properties": {
        "available": {
          "type": "boolean"
        },
        "running": {
          "type": "boolean"
        },
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "configurationRevision": {
          "type": [
            "string",
            "null"
          ]
        },
        "address": {
          "type": [
            "string",
            "null"
          ]
        },
        "lastError": {
          "type": [
            "string",
            "null"
          ]
        },
        "certificateFingerprint": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "sessionConnections": {
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint32",
            "minimum": 0
          },
          "default": {}
        },
        "endpointId": {
          "type": [
            "string",
            "null"
          ]
        },
        "addresses": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "relayUrls": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "available",
        "running",
        "connections",
        "addresses",
        "relayUrls"
      ]
    }
  }
}
```

:::

### collaboration.grants.set {#rpc-collaboration-grants-set}

Descripción del contrato:

```text
Updates an identity grant with an atomic revision precondition
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GrantSet",
  "type": "object",
  "properties": {
    "principalId": {
      "type": "string"
    },
    "expectedRevision": {
      "type": "string"
    },
    "grant": {
      "$ref": "#/$defs/Grant"
    }
  },
  "additionalProperties": false,
  "required": [
    "principalId",
    "expectedRevision",
    "grant"
  ],
  "$defs": {
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.hello {#rpc-collaboration-hello}

Descripción del contrato:

```text
Negotiates the authenticated remote protocol
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "HelloParams",
  "type": "object",
  "properties": {
    "protocolVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "clientVersion": {
      "type": "string"
    },
    "clientKind": {
      "$ref": "#/$defs/ClientKind"
    }
  },
  "additionalProperties": false,
  "required": [
    "protocolVersion",
    "clientVersion",
    "clientKind"
  ],
  "$defs": {
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "HelloResult",
  "type": "object",
  "properties": {
    "protocolVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "connectionId": {
      "type": "string"
    },
    "principalId": {
      "type": "string"
    },
    "sessionId": {
      "type": "string"
    },
    "grantRevision": {
      "type": "string"
    },
    "capabilities": {
      "type": "array",
      "uniqueItems": true,
      "items": {
        "$ref": "#/$defs/Capability"
      }
    },
    "resourceRestrictions": {
      "type": "object",
      "properties": {
        "automation": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "competition": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "live": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "plugin": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "ranking": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "viewer": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "widget": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "workflow": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false
    },
    "serverTime": {
      "type": "integer",
      "format": "int64"
    },
    "limits": {
      "$ref": "#/$defs/RemoteLimits"
    },
    "features": {
      "type": "object",
      "additionalProperties": {
        "type": "boolean"
      }
    },
    "subscriptionDomains": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/StreamDomain"
      },
      "default": []
    }
  },
  "required": [
    "protocolVersion",
    "hostId",
    "hostInstanceId",
    "connectionId",
    "principalId",
    "sessionId",
    "grantRevision",
    "capabilities",
    "resourceRestrictions",
    "serverTime",
    "limits",
    "features"
  ],
  "$defs": {
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "RemoteLimits": {
      "type": "object",
      "properties": {
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "connectionsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "frameBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "paramsBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "pendingCalls": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestsPerSecond": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestBurst": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "commandIdsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 100000
        }
      },
      "additionalProperties": false,
      "required": [
        "connections",
        "connectionsPerPrincipal",
        "frameBytes",
        "paramsBytes",
        "pendingCalls",
        "requestsPerSecond",
        "requestBurst"
      ]
    },
    "StreamDomain": {
      "type": "string",
      "enum": [
        "live",
        "points",
        "rankings",
        "competitions",
        "workflows",
        "automation",
        "plugins",
        "widgets",
        "commands"
      ]
    }
  }
}
```

:::

### collaboration.invites.create {#rpc-collaboration-invites-create}

Descripción del contrato:

```text
Creates a one-use owner-approved invitation; secret returned once
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "InviteCreate",
  "type": "object",
  "properties": {
    "grant": {
      "$ref": "#/$defs/Grant",
      "default": {
        "capabilities": [
          "live.read"
        ],
        "resources": {},
        "settingsFields": {},
        "actions": {},
        "maxPointsDelta": null
      }
    }
  },
  "additionalProperties": false,
  "$defs": {
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "InviteSecret",
  "description": "Never implements Debug: the secret is returned only once to the owner.",
  "type": "object",
  "properties": {
    "inviteId": {
      "type": "string"
    },
    "secret": {
      "type": "string"
    },
    "expiresAt": {
      "type": "integer",
      "format": "int64"
    }
  },
  "required": [
    "inviteId",
    "secret",
    "expiresAt"
  ]
}
```

:::

### collaboration.invites.list {#rpc-collaboration-invites-list}

Descripción del contrato:

```text
Returns a redacted invitation page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ListQuery",
  "description": "Keyset pagination over immutable IDs, not a snapshot. Restart without a\ncursor to discover records created before an already-consumed cursor.",
  "type": "object",
  "properties": {
    "after": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "InvitationsResult",
  "type": "object",
  "properties": {
    "invitations": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Invitation"
      }
    },
    "nextAfter": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "invitations"
  ],
  "$defs": {
    "Invitation": {
      "type": "object",
      "properties": {
        "inviteId": {
          "type": "string"
        },
        "grant": {
          "$ref": "#/$defs/Grant"
        },
        "expiresAt": {
          "type": "integer",
          "format": "int64"
        },
        "state": {
          "type": "string"
        }
      },
      "required": [
        "inviteId",
        "grant",
        "expiresAt",
        "state"
      ]
    },
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

### collaboration.invites.revoke {#rpc-collaboration-invites-revoke}

Descripción del contrato:

```text
Revokes an invitation and its pending exchange
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.me {#rpc-collaboration-me}

Descripción del contrato:

```text
Shows only the authenticated caller's effective identity and grants
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Authenticated",
  "type": "object",
  "properties": {
    "principalId": {
      "type": "string"
    },
    "sessionId": {
      "type": "string"
    },
    "grant": {
      "$ref": "#/$defs/Grant"
    },
    "grantRevision": {
      "type": "string"
    },
    "clientKind": {
      "$ref": "#/$defs/ClientKind"
    },
    "accessExpiresAt": {
      "type": "integer",
      "format": "int64"
    }
  },
  "required": [
    "principalId",
    "sessionId",
    "grant",
    "grantRevision",
    "clientKind",
    "accessExpiresAt"
  ],
  "$defs": {
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    },
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    }
  }
}
```

:::

### collaboration.principals.get {#rpc-collaboration-principals-get}

Descripción del contrato:

```text
Returns one owner-visible identity and its current permission revision
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Principal",
  "type": "object",
  "properties": {
    "principalId": {
      "type": "string"
    },
    "clientLabel": {
      "type": "string"
    },
    "clientKind": {
      "$ref": "#/$defs/ClientKind"
    },
    "grant": {
      "$ref": "#/$defs/Grant"
    },
    "grantRevision": {
      "type": "string"
    },
    "revoked": {
      "type": "boolean"
    }
  },
  "required": [
    "principalId",
    "clientLabel",
    "clientKind",
    "grant",
    "grantRevision",
    "revoked"
  ],
  "$defs": {
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    },
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

### collaboration.principals.list {#rpc-collaboration-principals-list}

Descripción del contrato:

```text
Returns approved identities and grants in a bounded page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ListQuery",
  "description": "Keyset pagination over immutable IDs, not a snapshot. Restart without a\ncursor to discover records created before an already-consumed cursor.",
  "type": "object",
  "properties": {
    "after": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PrincipalsResult",
  "type": "object",
  "properties": {
    "principals": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Principal"
      }
    },
    "nextAfter": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "principals"
  ],
  "$defs": {
    "Principal": {
      "type": "object",
      "properties": {
        "principalId": {
          "type": "string"
        },
        "clientLabel": {
          "type": "string"
        },
        "clientKind": {
          "$ref": "#/$defs/ClientKind"
        },
        "grant": {
          "$ref": "#/$defs/Grant"
        },
        "grantRevision": {
          "type": "string"
        },
        "revoked": {
          "type": "boolean"
        }
      },
      "required": [
        "principalId",
        "clientLabel",
        "clientKind",
        "grant",
        "grantRevision",
        "revoked"
      ]
    },
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    },
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

### collaboration.principals.revoke {#rpc-collaboration-principals-revoke}

Descripción del contrato:

```text
Revokes an identity and all its sessions
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.requests.approve {#rpc-collaboration-requests-approve}

Descripción del contrato:

```text
Approves a device with its invitation's maximum grant
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.requests.list {#rpc-collaboration-requests-list}

Descripción del contrato:

```text
Returns devices awaiting owner approval in a bounded page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ListQuery",
  "description": "Keyset pagination over immutable IDs, not a snapshot. Restart without a\ncursor to discover records created before an already-consumed cursor.",
  "type": "object",
  "properties": {
    "after": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RequestsResult",
  "type": "object",
  "properties": {
    "requests": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PairingRequest"
      }
    },
    "nextAfter": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "requests"
  ],
  "$defs": {
    "PairingRequest": {
      "type": "object",
      "properties": {
        "requestId": {
          "type": "string"
        },
        "clientLabel": {
          "type": "string"
        },
        "clientKind": {
          "$ref": "#/$defs/ClientKind"
        },
        "grant": {
          "$ref": "#/$defs/Grant"
        },
        "state": {
          "type": "string"
        },
        "expiresAt": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "requestId",
        "clientLabel",
        "clientKind",
        "grant",
        "state",
        "expiresAt"
      ]
    },
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    },
    "Grant": {
      "type": "object",
      "properties": {
        "capabilities": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/Capability"
          },
          "default": []
        },
        "resources": {
          "description": "Missing kind means unrestricted within a capability. An empty set\nexplicitly denies that resource kind; IDs never contain wildcards.",
          "type": "object",
          "properties": {
            "automation": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "competition": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "live": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "plugin": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "ranking": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "viewer": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "widget": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            },
            "workflow": {
              "type": "array",
              "uniqueItems": true,
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "default": {}
        },
        "settingsFields": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "actions": {
          "type": "object",
          "additionalProperties": {
            "type": "array",
            "uniqueItems": true,
            "items": {
              "type": "string"
            }
          },
          "default": {}
        },
        "maxPointsDelta": {
          "type": [
            "number",
            "null"
          ],
          "format": "double",
          "default": null
        },
        "effects": {
          "description": "External effects deny by default. Unlike legacy resource restrictions,\na missing or empty policy never means unrestricted access.",
          "$ref": "#/$defs/EffectGrants"
        },
        "automationDelegation": {
          "description": "Missing on legacy grants; reusable execution is bounded by this policy.",
          "anyOf": [
            {
              "$ref": "#/$defs/AutomationDelegation"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false
    },
    "Capability": {
      "description": "Strings are stable protocol capability identifiers, never role names.",
      "type": "string",
      "enum": [
        "live.read",
        "points.read",
        "points.adjust",
        "rankings.read",
        "rankings.manage",
        "competitions.read",
        "competitions.manage",
        "workflows.read",
        "workflows.edit",
        "workflows.toggle",
        "automation.read",
        "automation.edit",
        "automation.toggle",
        "plugins.read",
        "plugins.toggle",
        "plugins.settings.read",
        "plugins.settings.write",
        "plugins.action.execute",
        "widgets.read",
        "widgets.configure",
        "commands.read",
        "http.request",
        "audio.play",
        "events.emit",
        "scripts.execute"
      ]
    },
    "EffectGrants": {
      "type": "object",
      "properties": {
        "http": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/HttpEffectGrant"
          },
          "default": []
        },
        "audio": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/AudioEffectGrant"
          },
          "default": []
        },
        "emitTopics": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "HttpEffectGrant": {
      "type": "object",
      "properties": {
        "origin": {
          "type": "string"
        },
        "methods": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "paths": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "queryFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "headerNames": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "renderFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "bodyFields": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "allowTextBody": {
          "type": "boolean"
        },
        "maxBodyBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "maxResponseBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "allowPrivateNetwork": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "origin",
        "methods",
        "paths",
        "queryFields",
        "headerNames",
        "renderFields",
        "bodyFields",
        "allowTextBody",
        "maxBodyBytes",
        "maxResponseBytes",
        "allowPrivateNetwork"
      ]
    },
    "AudioEffectGrant": {
      "type": "object",
      "properties": {
        "fileRefs": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        },
        "output": {
          "type": "string"
        },
        "maxVolume": {
          "type": "number",
          "format": "double"
        },
        "overlaps": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "fileRefs",
        "output",
        "maxVolume",
        "overlaps"
      ]
    },
    "AutomationDelegation": {
      "type": "object",
      "properties": {
        "effects": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "$ref": "#/$defs/DelegatedAutomationEffect"
          }
        },
        "allowDynamicTargets": {
          "type": "boolean"
        },
        "allowOwnerEdits": {
          "description": "Explicitly allow scoped changes to existing Owner definitions.",
          "type": "boolean"
        },
        "allowOwnerSource": {
          "description": "Explicitly share Owner source, which can include sensitive values.",
          "type": "boolean"
        },
        "allowOtherAuthorEdits": {
          "description": "Allow scoped definitions authored by another moderator to be replaced.",
          "type": "boolean"
        },
        "allowOtherAuthorSource": {
          "description": "Share full source of scoped definitions authored by other moderators.",
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "effects",
        "allowDynamicTargets"
      ]
    },
    "DelegatedAutomationEffect": {
      "description": "Explicit policy for future reusable delegated automation execution. This\nis not itself an execution permit: the host must validate the saved closure\nand current subjects before it may be used at runtime.",
      "type": "string",
      "enum": [
        "log",
        "delay",
        "points",
        "http",
        "audio",
        "emit",
        "script"
      ]
    }
  }
}
```

:::

### collaboration.requests.reject {#rpc-collaboration-requests-reject}

Descripción del contrato:

```text
Rejects a pending device
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.resume {#rpc-collaboration-resume}

Descripción del contrato:

```text
Resumes retained reliable notifications under the same session and grant
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ResumeParams",
  "type": "object",
  "properties": {
    "subscriptionId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "lastAppliedSequence": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "subscriptionId",
    "hostInstanceId",
    "lastAppliedSequence"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ResumeResult",
  "type": "object",
  "properties": {
    "subscriptionId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "grantRevision": {
      "type": "string"
    },
    "afterSequence": {
      "type": "string"
    },
    "throughSequence": {
      "type": "string"
    },
    "replaying": {
      "type": "boolean"
    }
  },
  "required": [
    "subscriptionId",
    "hostInstanceId",
    "grantRevision",
    "afterSequence",
    "throughSequence",
    "replaying"
  ]
}
```

:::

### collaboration.sessions.list {#rpc-collaboration-sessions-list}

Descripción del contrato:

```text
Returns a redacted independent device session page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ListQuery",
  "description": "Keyset pagination over immutable IDs, not a snapshot. Restart without a\ncursor to discover records created before an already-consumed cursor.",
  "type": "object",
  "properties": {
    "after": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SessionsResult",
  "type": "object",
  "properties": {
    "sessions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Session"
      }
    },
    "nextAfter": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "sessions"
  ],
  "$defs": {
    "Session": {
      "type": "object",
      "properties": {
        "sessionId": {
          "type": "string"
        },
        "principalId": {
          "type": "string"
        },
        "clientLabel": {
          "type": "string",
          "default": ""
        },
        "clientKind": {
          "$ref": "#/$defs/ClientKind"
        },
        "createdAt": {
          "type": "integer",
          "format": "int64"
        },
        "lastActivityAt": {
          "type": "integer",
          "format": "int64"
        },
        "expiresAt": {
          "type": "integer",
          "format": "int64"
        },
        "revoked": {
          "type": "boolean"
        }
      },
      "required": [
        "sessionId",
        "principalId",
        "clientKind",
        "createdAt",
        "lastActivityAt",
        "expiresAt",
        "revoked"
      ]
    },
    "ClientKind": {
      "type": "string",
      "enum": [
        "desktop",
        "browser",
        "agent"
      ]
    }
  }
}
```

:::

### collaboration.sessions.revoke {#rpc-collaboration-sessions-revoke}

Descripción del contrato:

```text
Revokes only the selected device session
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### collaboration.snapshot {#rpc-collaboration-snapshot}

Descripción del contrato:

```text
Captures an immutable authorized baseline or retrieves its next page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SnapshotParams",
  "type": "object",
  "properties": {
    "subscriptionId": {
      "type": "string"
    },
    "pageToken": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "subscriptionId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SnapshotPage",
  "type": "object",
  "properties": {
    "pointsLimit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint16",
      "minimum": 0,
      "maximum": 65535
    },
    "subscriptionId": {
      "type": "string"
    },
    "snapshotId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "grantRevision": {
      "type": "string"
    },
    "throughSequence": {
      "type": "string"
    },
    "domains": {
      "type": "array",
      "uniqueItems": true,
      "items": {
        "$ref": "#/$defs/StreamDomain"
      }
    },
    "workflows": {
      "type": "array",
      "items": true
    },
    "points": {
      "type": "array",
      "items": true
    },
    "automation": {
      "type": "array",
      "items": true
    },
    "competitions": {
      "type": "array",
      "items": true
    },
    "resourceVersions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResourceVersion"
      }
    },
    "nextPageToken": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "subscriptionId",
    "snapshotId",
    "hostInstanceId",
    "grantRevision",
    "throughSequence",
    "domains",
    "workflows",
    "resourceVersions"
  ],
  "$defs": {
    "StreamDomain": {
      "type": "string",
      "enum": [
        "live",
        "points",
        "rankings",
        "competitions",
        "workflows",
        "automation",
        "plugins",
        "widgets",
        "commands"
      ]
    },
    "ResourceVersion": {
      "description": "Persisted resource version, shared with metadata-aware domain adapters.",
      "type": "object",
      "properties": {
        "kind": {
          "$ref": "#/$defs/ResourceKind"
        },
        "id": {
          "type": "string"
        },
        "scope": {
          "type": "string"
        },
        "revision": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "kind",
        "id",
        "scope",
        "revision"
      ]
    },
    "ResourceKind": {
      "type": "string",
      "enum": [
        "live",
        "viewer",
        "ranking",
        "competition",
        "workflow",
        "automation",
        "plugin",
        "widget"
      ]
    }
  }
}
```

:::

### collaboration.status {#rpc-collaboration-status}

Descripción del contrato:

```text
Local-owner collaboration configuration and session counts
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Status",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "configuration": {
      "$ref": "#/$defs/Configuration"
    },
    "configurationRevision": {
      "type": "string"
    },
    "activeSessions": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "pendingRequests": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "gateway": {
      "$ref": "#/$defs/GatewayStatus"
    },
    "peerGateway": {
      "$ref": "#/$defs/PeerGatewayStatus",
      "default": {
        "available": false,
        "running": false,
        "connections": 0,
        "configurationRevision": null,
        "address": null,
        "lastError": null,
        "certificateFingerprint": null,
        "sessionConnections": {},
        "endpointId": null,
        "addresses": [],
        "relayUrls": []
      }
    }
  },
  "required": [
    "hostId",
    "hostInstanceId",
    "configuration",
    "configurationRevision",
    "activeSessions",
    "pendingRequests",
    "gateway"
  ],
  "$defs": {
    "Configuration": {
      "type": "object",
      "properties": {
        "enabled": {
          "type": "boolean"
        },
        "peer": {
          "anyOf": [
            {
              "$ref": "#/$defs/PeerConfiguration"
            },
            {
              "type": "null"
            }
          ]
        },
        "bindAddress": {
          "type": "string",
          "default": "127.0.0.1:8788"
        },
        "advertisedOrigin": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "allowedOrigins": {
          "type": "array",
          "uniqueItems": true,
          "items": {
            "type": "string"
          },
          "default": []
        },
        "tlsCertificate": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "tlsPrivateKey": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "tlsProxy": {
          "type": "boolean",
          "default": false
        },
        "limits": {
          "$ref": "#/$defs/RemoteLimits",
          "default": {
            "connections": 8,
            "connectionsPerPrincipal": 4,
            "frameBytes": 1048576,
            "paramsBytes": 262144,
            "pendingCalls": 32,
            "requestsPerSecond": 30,
            "requestBurst": 60,
            "commandIdsPerPrincipal": 100000
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "enabled"
      ]
    },
    "PeerConfiguration": {
      "type": "object",
      "properties": {
        "relayUrls": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        }
      },
      "additionalProperties": false
    },
    "RemoteLimits": {
      "type": "object",
      "properties": {
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "connectionsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "frameBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "paramsBytes": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "pendingCalls": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestsPerSecond": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "requestBurst": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "commandIdsPerPrincipal": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 100000
        }
      },
      "additionalProperties": false,
      "required": [
        "connections",
        "connectionsPerPrincipal",
        "frameBytes",
        "paramsBytes",
        "pendingCalls",
        "requestsPerSecond",
        "requestBurst"
      ]
    },
    "GatewayStatus": {
      "type": "object",
      "properties": {
        "available": {
          "type": "boolean"
        },
        "running": {
          "type": "boolean"
        },
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "configurationRevision": {
          "type": [
            "string",
            "null"
          ]
        },
        "address": {
          "type": [
            "string",
            "null"
          ]
        },
        "lastError": {
          "type": [
            "string",
            "null"
          ]
        },
        "certificateFingerprint": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "sessionConnections": {
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint32",
            "minimum": 0
          },
          "default": {}
        }
      },
      "required": [
        "available",
        "running",
        "connections"
      ]
    },
    "PeerGatewayStatus": {
      "type": "object",
      "properties": {
        "available": {
          "type": "boolean"
        },
        "running": {
          "type": "boolean"
        },
        "connections": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "configurationRevision": {
          "type": [
            "string",
            "null"
          ]
        },
        "address": {
          "type": [
            "string",
            "null"
          ]
        },
        "lastError": {
          "type": [
            "string",
            "null"
          ]
        },
        "certificateFingerprint": {
          "type": [
            "string",
            "null"
          ],
          "default": null
        },
        "sessionConnections": {
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint32",
            "minimum": 0
          },
          "default": {}
        },
        "endpointId": {
          "type": [
            "string",
            "null"
          ]
        },
        "addresses": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "relayUrls": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "available",
        "running",
        "connections",
        "addresses",
        "relayUrls"
      ]
    }
  }
}
```

:::

### collaboration.subscribe {#rpc-collaboration-subscribe}

Descripción del contrato:

```text
Creates one authorized bounded recovery stream for this connection
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SubscribeParams",
  "type": "object",
  "properties": {
    "domains": {
      "type": "array",
      "uniqueItems": true,
      "items": {
        "$ref": "#/$defs/StreamDomain"
      }
    },
    "feed": {
      "type": "boolean",
      "default": false
    },
    "pointsLimit": {
      "description": "None is the complete permitted set; Some(n) is a top-N display view.\nSome(0) requests only reliable invalidations, with no baseline point rows.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint16",
      "minimum": 0,
      "maximum": 65535
    }
  },
  "additionalProperties": false,
  "required": [
    "domains"
  ],
  "$defs": {
    "StreamDomain": {
      "type": "string",
      "enum": [
        "live",
        "points",
        "rankings",
        "competitions",
        "workflows",
        "automation",
        "plugins",
        "widgets",
        "commands"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SubscribeResult",
  "type": "object",
  "properties": {
    "pointsLimit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint16",
      "minimum": 0,
      "maximum": 65535
    },
    "subscriptionId": {
      "type": "string"
    },
    "hostInstanceId": {
      "type": "string"
    },
    "grantRevision": {
      "type": "string"
    },
    "domains": {
      "type": "array",
      "uniqueItems": true,
      "items": {
        "$ref": "#/$defs/StreamDomain"
      }
    },
    "retainedEvents": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "retainedBytes": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "retentionSeconds": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "snapshotSeconds": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "subscriptionId",
    "hostInstanceId",
    "grantRevision",
    "domains",
    "retainedEvents",
    "retainedBytes",
    "retentionSeconds",
    "snapshotSeconds"
  ],
  "$defs": {
    "StreamDomain": {
      "type": "string",
      "enum": [
        "live",
        "points",
        "rankings",
        "competitions",
        "workflows",
        "automation",
        "plugins",
        "widgets",
        "commands"
      ]
    }
  }
}
```

:::

### competitions.action {#rpc-competitions-action}

Descripción del contrato:

```text
Read winner action status
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionActionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "generation"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionActionResult",
  "type": "object",
  "properties": {
    "action": {
      "anyOf": [
        {
          "$ref": "#/$defs/ActionExecution"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "$defs": {
    "ActionExecution": {
      "type": "object",
      "properties": {
        "competitionId": {
          "type": "string"
        },
        "generation": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "actionId": {
          "type": "string"
        },
        "status": {
          "$ref": "#/$defs/ActionStatus"
        },
        "reason": {
          "description": "Sanitized, machine-readable reason; never includes action inputs.",
          "type": [
            "string",
            "null"
          ]
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "competitionId",
        "generation",
        "actionId",
        "status",
        "createdAt",
        "updatedAt"
      ]
    },
    "ActionStatus": {
      "description": "Public execution status omits action inputs and idempotency keys.",
      "type": "string",
      "enum": [
        "pending",
        "running",
        "completed",
        "failed",
        "uncertain"
      ]
    }
  }
}
```

:::

### competitions.cancel {#rpc-competitions-cancel}

Descripción del contrato:

```text
Transition a competition with a revision-bound command
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionStopParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "expectedGeneration": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### competitions.candidates {#rpc-competitions-candidates}

Descripción del contrato:

```text
Read tied leaders awaiting manual selection
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ManualCandidates",
  "type": "object",
  "properties": {
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "candidates": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Entry"
      }
    }
  },
  "required": [
    "generation",
    "candidates"
  ],
  "$defs": {
    "Entry": {
      "description": "Optional display data supplied by a source adapter. Identity and scores\nremain the ranking key and integer score, never these presentation fields.",
      "type": "object",
      "properties": {
        "key": {
          "type": "string"
        },
        "rank": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "score": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "label": {
          "type": "string",
          "default": ""
        },
        "userId": {
          "type": [
            "string",
            "null"
          ]
        },
        "uniqueId": {
          "type": [
            "string",
            "null"
          ]
        },
        "nickname": {
          "type": [
            "string",
            "null"
          ]
        },
        "avatarUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "giftId": {
          "type": [
            "string",
            "null"
          ]
        },
        "iconUrl": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "key",
        "rank",
        "score"
      ]
    }
  }
}
```

:::

### competitions.create {#rpc-competitions-create}

Descripción del contrato:

```text
Create a competition definition
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Definition",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "kind": {
      "$ref": "#/$defs/CompetitionKind"
    },
    "rankingId": {
      "type": "string"
    },
    "options": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OptionDefinition"
      }
    },
    "selectionMode": {
      "$ref": "#/$defs/SelectionMode"
    },
    "tiePolicy": {
      "$ref": "#/$defs/TiePolicy"
    },
    "durationMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "voteLimit": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "allowSwitch": {
      "type": "boolean"
    },
    "minimumParticipants": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "targetScore": {
      "description": "Leaderboard challenges: the leader must reach this score to win.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "onUserWin": {
      "description": "Action for winners that are users rather than options (participant\ndraws and leaderboard challenges).",
      "anyOf": [
        {
          "$ref": "#/$defs/WinnerAction"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "schemaVersion",
    "id",
    "name",
    "kind",
    "rankingId",
    "options",
    "selectionMode",
    "tiePolicy",
    "voteLimit",
    "allowSwitch",
    "minimumParticipants"
  ],
  "$defs": {
    "CompetitionKind": {
      "type": "string",
      "enum": [
        "poll",
        "weighted_poll",
        "leaderboard_challenge",
        "team_battle",
        "random_draw",
        "weighted_draw",
        "roulette"
      ]
    },
    "OptionDefinition": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "commands": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "giftIds": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "imageUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "onWin": {
          "anyOf": [
            {
              "$ref": "#/$defs/WinnerAction"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "id",
        "label"
      ]
    },
    "WinnerAction": {
      "description": "A reference to an existing automation action; execution remains the\nresponsibility of the host automation runtime and its capability checks.",
      "type": "object",
      "properties": {
        "actionId": {
          "type": "string"
        },
        "inputs": true
      },
      "required": [
        "actionId",
        "inputs"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### competitions.delete {#rpc-competitions-delete}

Descripción del contrato:

```text
Delete a competition definition without results
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### competitions.finish {#rpc-competitions-finish}

Descripción del contrato:

```text
Close and finalize an eligible competition
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ResultRecord",
  "description": "A finalized generation's immutable selection. The persisted eligible set\nis the authority for replay and audit, not a widget animation.",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "competitionId": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "rankingId": {
      "type": "string"
    },
    "rankingRevision": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "finalizedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "selection": {
      "$ref": "#/$defs/Selection"
    }
  },
  "required": [
    "schemaVersion",
    "competitionId",
    "generation",
    "rankingId",
    "rankingRevision",
    "finalizedAt",
    "selection"
  ],
  "$defs": {
    "Selection": {
      "type": "object",
      "properties": {
        "mode": {
          "$ref": "#/$defs/SelectionMode"
        },
        "tiePolicy": {
          "$ref": "#/$defs/TiePolicy"
        },
        "eligible": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Candidate"
          }
        },
        "winner": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "mode",
        "tiePolicy",
        "eligible"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    },
    "Candidate": {
      "type": "object",
      "properties": {
        "key": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "key",
        "weight"
      ]
    }
  }
}
```

:::

### competitions.get {#rpc-competitions-get}

Descripción del contrato:

```text
Get a competition definition
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Definition",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "kind": {
      "$ref": "#/$defs/CompetitionKind"
    },
    "rankingId": {
      "type": "string"
    },
    "options": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OptionDefinition"
      }
    },
    "selectionMode": {
      "$ref": "#/$defs/SelectionMode"
    },
    "tiePolicy": {
      "$ref": "#/$defs/TiePolicy"
    },
    "durationMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "voteLimit": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "allowSwitch": {
      "type": "boolean"
    },
    "minimumParticipants": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "targetScore": {
      "description": "Leaderboard challenges: the leader must reach this score to win.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "onUserWin": {
      "description": "Action for winners that are users rather than options (participant\ndraws and leaderboard challenges).",
      "anyOf": [
        {
          "$ref": "#/$defs/WinnerAction"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "schemaVersion",
    "id",
    "name",
    "kind",
    "rankingId",
    "options",
    "selectionMode",
    "tiePolicy",
    "voteLimit",
    "allowSwitch",
    "minimumParticipants"
  ],
  "$defs": {
    "CompetitionKind": {
      "type": "string",
      "enum": [
        "poll",
        "weighted_poll",
        "leaderboard_challenge",
        "team_battle",
        "random_draw",
        "weighted_draw",
        "roulette"
      ]
    },
    "OptionDefinition": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "commands": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "giftIds": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "imageUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "onWin": {
          "anyOf": [
            {
              "$ref": "#/$defs/WinnerAction"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "id",
        "label"
      ]
    },
    "WinnerAction": {
      "description": "A reference to an existing automation action; execution remains the\nresponsibility of the host automation runtime and its capability checks.",
      "type": "object",
      "properties": {
        "actionId": {
          "type": "string"
        },
        "inputs": true
      },
      "required": [
        "actionId",
        "inputs"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    }
  }
}
```

:::

### competitions.list {#rpc-competitions-list}

Descripción del contrato:

```text
List competition definitions
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionList",
  "type": "object",
  "properties": {
    "competitions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Definition"
      }
    }
  },
  "required": [
    "competitions"
  ],
  "$defs": {
    "Definition": {
      "type": "object",
      "properties": {
        "schemaVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/CompetitionKind"
        },
        "rankingId": {
          "type": "string"
        },
        "options": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/OptionDefinition"
          }
        },
        "selectionMode": {
          "$ref": "#/$defs/SelectionMode"
        },
        "tiePolicy": {
          "$ref": "#/$defs/TiePolicy"
        },
        "durationMs": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        },
        "voteLimit": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "allowSwitch": {
          "type": "boolean"
        },
        "minimumParticipants": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "targetScore": {
          "description": "Leaderboard challenges: the leader must reach this score to win.",
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        },
        "onUserWin": {
          "description": "Action for winners that are users rather than options (participant\ndraws and leaderboard challenges).",
          "anyOf": [
            {
              "$ref": "#/$defs/WinnerAction"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "schemaVersion",
        "id",
        "name",
        "kind",
        "rankingId",
        "options",
        "selectionMode",
        "tiePolicy",
        "voteLimit",
        "allowSwitch",
        "minimumParticipants"
      ]
    },
    "CompetitionKind": {
      "type": "string",
      "enum": [
        "poll",
        "weighted_poll",
        "leaderboard_challenge",
        "team_battle",
        "random_draw",
        "weighted_draw",
        "roulette"
      ]
    },
    "OptionDefinition": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "commands": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "giftIds": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "imageUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "onWin": {
          "anyOf": [
            {
              "$ref": "#/$defs/WinnerAction"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "id",
        "label"
      ]
    },
    "WinnerAction": {
      "description": "A reference to an existing automation action; execution remains the\nresponsibility of the host automation runtime and its capability checks.",
      "type": "object",
      "properties": {
        "actionId": {
          "type": "string"
        },
        "inputs": true
      },
      "required": [
        "actionId",
        "inputs"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    }
  }
}
```

:::

### competitions.markActionUncertain {#rpc-competitions-mark-action-uncertain}

Descripción del contrato:

```text
Mark a stranded running winner action uncertain
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionActionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "generation"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### competitions.pause {#rpc-competitions-pause}

Descripción del contrato:

```text
Transition a competition with a revision-bound command
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionStopParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "expectedGeneration": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### competitions.resolveAction {#rpc-competitions-resolve-action}

Descripción del contrato:

```text
Resolve an uncertain winner action without dispatching it
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ResolveCompetitionAction",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "resolution": {
      "$ref": "#/$defs/ActionResolution"
    }
  },
  "required": [
    "id",
    "generation",
    "resolution"
  ],
  "$defs": {
    "ActionResolution": {
      "type": "string",
      "enum": [
        "completed",
        "failed"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### competitions.results {#rpc-competitions-results}

Descripción del contrato:

```text
Read committed competition result history
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionResultsRequest",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "beforeGeneration": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0,
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionResults",
  "type": "object",
  "properties": {
    "results": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ResultRecord"
      }
    },
    "nextBeforeGeneration": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "results"
  ],
  "$defs": {
    "ResultRecord": {
      "description": "A finalized generation's immutable selection. The persisted eligible set\nis the authority for replay and audit, not a widget animation.",
      "type": "object",
      "properties": {
        "schemaVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "competitionId": {
          "type": "string"
        },
        "generation": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "rankingId": {
          "type": "string"
        },
        "rankingRevision": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "finalizedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "selection": {
          "$ref": "#/$defs/Selection"
        }
      },
      "required": [
        "schemaVersion",
        "competitionId",
        "generation",
        "rankingId",
        "rankingRevision",
        "finalizedAt",
        "selection"
      ]
    },
    "Selection": {
      "type": "object",
      "properties": {
        "mode": {
          "$ref": "#/$defs/SelectionMode"
        },
        "tiePolicy": {
          "$ref": "#/$defs/TiePolicy"
        },
        "eligible": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Candidate"
          }
        },
        "winner": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "mode",
        "tiePolicy",
        "eligible"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    },
    "Candidate": {
      "type": "object",
      "properties": {
        "key": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "key",
        "weight"
      ]
    }
  }
}
```

:::

### competitions.resume {#rpc-competitions-resume}

Descripción del contrato:

```text
Transition a competition with a revision-bound command
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionStopParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "expectedGeneration": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### competitions.selectWinner {#rpc-competitions-select-winner}

Descripción del contrato:

```text
Resolve a closed manual highest-score tie
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SelectWinner",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "winnerId": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "winnerId",
    "generation"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ResultRecord",
  "description": "A finalized generation's immutable selection. The persisted eligible set\nis the authority for replay and audit, not a widget animation.",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "competitionId": {
      "type": "string"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "rankingId": {
      "type": "string"
    },
    "rankingRevision": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "finalizedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "selection": {
      "$ref": "#/$defs/Selection"
    }
  },
  "required": [
    "schemaVersion",
    "competitionId",
    "generation",
    "rankingId",
    "rankingRevision",
    "finalizedAt",
    "selection"
  ],
  "$defs": {
    "Selection": {
      "type": "object",
      "properties": {
        "mode": {
          "$ref": "#/$defs/SelectionMode"
        },
        "tiePolicy": {
          "$ref": "#/$defs/TiePolicy"
        },
        "eligible": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Candidate"
          }
        },
        "winner": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "mode",
        "tiePolicy",
        "eligible"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    },
    "Candidate": {
      "type": "object",
      "properties": {
        "key": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "key",
        "weight"
      ]
    }
  }
}
```

:::

### competitions.start {#rpc-competitions-start}

Descripción del contrato:

```text
Transition a competition with a revision-bound command
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionStopParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "expectedGeneration": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### competitions.state {#rpc-competitions-state}

Descripción del contrato:

```text
Read durable competition lifecycle state
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LifecycleState",
  "description": "Durable lifecycle; absolute deadlines are supplied by the host clock.",
  "type": "object",
  "properties": {
    "lifecycle": {
      "$ref": "#/$defs/Lifecycle"
    },
    "generation": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "deadlineMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "remainingMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "lifecycle",
    "generation"
  ],
  "$defs": {
    "Lifecycle": {
      "type": "string",
      "enum": [
        "draft",
        "active",
        "paused",
        "finalizing",
        "finished",
        "cancelled",
        "failed"
      ]
    }
  }
}
```

:::

### competitions.summary {#rpc-competitions-summary}

Descripción del contrato:

```text
Read bounded authorized competition status without definitions or participants
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionSummaryParams",
  "type": "object",
  "properties": {
    "after": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    },
    "includeRevision": {
      "type": "boolean",
      "default": false
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CompetitionSummaryPage",
  "type": "object",
  "properties": {
    "competitions": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CompetitionSummary"
      }
    },
    "nextAfter": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "competitions"
  ],
  "$defs": {
    "CompetitionSummary": {
      "description": "Read-only remote projection. Definitions, commands, winner actions,\nranking IDs and participant information never leave the host here.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/CompetitionKind"
        },
        "lifecycle": {
          "$ref": "#/$defs/Lifecycle"
        },
        "generation": {
          "type": "string"
        },
        "revision": {
          "type": [
            "string",
            "null"
          ]
        },
        "deadlineMs": {
          "type": [
            "string",
            "null"
          ]
        },
        "remainingMs": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "kind",
        "lifecycle",
        "generation"
      ]
    },
    "CompetitionKind": {
      "type": "string",
      "enum": [
        "poll",
        "weighted_poll",
        "leaderboard_challenge",
        "team_battle",
        "random_draw",
        "weighted_draw",
        "roulette"
      ]
    },
    "Lifecycle": {
      "type": "string",
      "enum": [
        "draft",
        "active",
        "paused",
        "finalizing",
        "finished",
        "cancelled",
        "failed"
      ]
    }
  }
}
```

:::

### competitions.update {#rpc-competitions-update}

Descripción del contrato:

```text
Update a competition definition without results
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Definition",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "kind": {
      "$ref": "#/$defs/CompetitionKind"
    },
    "rankingId": {
      "type": "string"
    },
    "options": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/OptionDefinition"
      }
    },
    "selectionMode": {
      "$ref": "#/$defs/SelectionMode"
    },
    "tiePolicy": {
      "$ref": "#/$defs/TiePolicy"
    },
    "durationMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "voteLimit": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "allowSwitch": {
      "type": "boolean"
    },
    "minimumParticipants": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "targetScore": {
      "description": "Leaderboard challenges: the leader must reach this score to win.",
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "onUserWin": {
      "description": "Action for winners that are users rather than options (participant\ndraws and leaderboard challenges).",
      "anyOf": [
        {
          "$ref": "#/$defs/WinnerAction"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "schemaVersion",
    "id",
    "name",
    "kind",
    "rankingId",
    "options",
    "selectionMode",
    "tiePolicy",
    "voteLimit",
    "allowSwitch",
    "minimumParticipants"
  ],
  "$defs": {
    "CompetitionKind": {
      "type": "string",
      "enum": [
        "poll",
        "weighted_poll",
        "leaderboard_challenge",
        "team_battle",
        "random_draw",
        "weighted_draw",
        "roulette"
      ]
    },
    "OptionDefinition": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "commands": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "giftIds": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "imageUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "onWin": {
          "anyOf": [
            {
              "$ref": "#/$defs/WinnerAction"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "required": [
        "id",
        "label"
      ]
    },
    "WinnerAction": {
      "description": "A reference to an existing automation action; execution remains the\nresponsibility of the host automation runtime and its capability checks.",
      "type": "object",
      "properties": {
        "actionId": {
          "type": "string"
        },
        "inputs": true
      },
      "required": [
        "actionId",
        "inputs"
      ]
    },
    "SelectionMode": {
      "type": "string",
      "enum": [
        "highest_score",
        "uniform_random",
        "weighted_random"
      ]
    },
    "TiePolicy": {
      "type": "string",
      "enum": [
        "manual",
        "stable",
        "random",
        "no_winner"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### creators.get {#rpc-creators-get}

Descripción del contrato:

```text
Creator record by uniqueId (defaults to the last connected creator)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorGetParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorGetResult",
  "type": "object",
  "properties": {
    "creator": true
  }
}
```

:::

### creators.history.clear {#rpc-creators-history-clear}

Descripción del contrato:

```text
Clears creator history and the last-creator pointer
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### creators.recent {#rpc-creators-recent}

Descripción del contrato:

```text
Recently connected creators, most recent first
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorsRecentParams",
  "type": "object",
  "properties": {
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64",
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorsRecentResult",
  "type": "object",
  "properties": {
    "creators": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "creators"
  ]
}
```

:::

### gifts.debug {#rpc-gifts-debug}

Descripción del contrato:

```text
Gift icon lookup plus the catalog size
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GiftDebugParams",
  "type": "object",
  "properties": {
    "giftId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GiftDebugResult",
  "type": "object",
  "properties": {
    "giftId": {
      "type": [
        "string",
        "null"
      ]
    },
    "iconUrl": {
      "type": [
        "string",
        "null"
      ]
    },
    "hasIcon": {
      "type": "boolean"
    },
    "totalGifts": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "hasIcon",
    "totalGifts"
  ]
}
```

:::

### gifts.list {#rpc-gifts-list}

Descripción del contrato:

```text
Persisted gift catalog ordered by diamond count
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GiftCatalogResult",
  "type": "object",
  "properties": {
    "gifts": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "gifts"
  ]
}
```

:::

### globals.delete {#rpc-globals-delete}

Descripción del contrato:

```text
Deletes one runtime global
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsDeleteParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    }
  },
  "required": [
    "key"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsDeleteResult",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "key",
    "deleted"
  ]
}
```

:::

### globals.get {#rpc-globals-get}

Descripción del contrato:

```text
Reads one runtime global by bare key
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsGetParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    }
  },
  "required": [
    "key"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsValueResult",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "value": {
      "type": "string"
    }
  },
  "required": [
    "key",
    "value"
  ]
}
```

:::

### globals.list {#rpc-globals-list}

Descripción del contrato:

```text
Lists every runtime global (bare key to text value)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsListResult",
  "type": "object",
  "properties": {
    "globals": {
      "type": "object",
      "additionalProperties": {
        "type": "string"
      }
    }
  },
  "required": [
    "globals"
  ]
}
```

:::

### globals.set {#rpc-globals-set}

Descripción del contrato:

```text
Creates or replaces one runtime global
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsSetParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "value": {
      "type": "string"
    }
  },
  "required": [
    "key",
    "value"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "GlobalsValueResult",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "value": {
      "type": "string"
    }
  },
  "required": [
    "key",
    "value"
  ]
}
```

:::

### globals.typed.list {#rpc-globals-typed-list}

Descripción del contrato:

```text
Reads local variable types, values and the revision required for saving
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RuntimeVariablesSnapshot",
  "type": "object",
  "properties": {
    "revision": {
      "type": "string"
    },
    "variables": {
      "type": "object",
      "additionalProperties": {
        "$ref": "#/$defs/RuntimeVariable"
      }
    }
  },
  "required": [
    "revision",
    "variables"
  ],
  "$defs": {
    "RuntimeVariable": {
      "description": "`value` retains the existing numeric API. Exact text accompanies integers\noutside JavaScript's safe range so a browser can edit another row without\nrounding an untouched native number. It is never emitted for a secret.",
      "type": "object",
      "properties": {
        "type": {
          "$ref": "#/$defs/RuntimeVariableKind"
        },
        "value": true,
        "numberText": {
          "description": "Required for integers outside JavaScript's exact range. The numeric\n`value` stays for compatibility; this text preserves the native value.",
          "type": [
            "string",
            "null"
          ],
          "maxLength": 4096
        }
      },
      "additionalProperties": false,
      "required": [
        "type",
        "value"
      ]
    },
    "RuntimeVariableKind": {
      "type": "string",
      "enum": [
        "text",
        "number",
        "boolean",
        "list",
        "secret"
      ]
    }
  }
}
```

:::

### globals.typed.replace {#rpc-globals-typed-replace}

Descripción del contrato:

```text
Atomically saves the reviewed local variable revision; never syncs values
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RuntimeVariablesReplace",
  "type": "object",
  "properties": {
    "expectedRevision": {
      "type": "string"
    },
    "variables": {
      "type": "object",
      "additionalProperties": {
        "$ref": "#/$defs/RuntimeVariable"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "expectedRevision",
    "variables"
  ],
  "$defs": {
    "RuntimeVariable": {
      "description": "`value` retains the existing numeric API. Exact text accompanies integers\noutside JavaScript's safe range so a browser can edit another row without\nrounding an untouched native number. It is never emitted for a secret.",
      "type": "object",
      "properties": {
        "type": {
          "$ref": "#/$defs/RuntimeVariableKind"
        },
        "value": true,
        "numberText": {
          "description": "Required for integers outside JavaScript's exact range. The numeric\n`value` stays for compatibility; this text preserves the native value.",
          "type": [
            "string",
            "null"
          ],
          "maxLength": 4096
        }
      },
      "additionalProperties": false,
      "required": [
        "type",
        "value"
      ]
    },
    "RuntimeVariableKind": {
      "type": "string",
      "enum": [
        "text",
        "number",
        "boolean",
        "list",
        "secret"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RuntimeVariablesSnapshot",
  "type": "object",
  "properties": {
    "revision": {
      "type": "string"
    },
    "variables": {
      "type": "object",
      "additionalProperties": {
        "$ref": "#/$defs/RuntimeVariable"
      }
    }
  },
  "required": [
    "revision",
    "variables"
  ],
  "$defs": {
    "RuntimeVariable": {
      "description": "`value` retains the existing numeric API. Exact text accompanies integers\noutside JavaScript's safe range so a browser can edit another row without\nrounding an untouched native number. It is never emitted for a secret.",
      "type": "object",
      "properties": {
        "type": {
          "$ref": "#/$defs/RuntimeVariableKind"
        },
        "value": true,
        "numberText": {
          "description": "Required for integers outside JavaScript's exact range. The numeric\n`value` stays for compatibility; this text preserves the native value.",
          "type": [
            "string",
            "null"
          ],
          "maxLength": 4096
        }
      },
      "additionalProperties": false,
      "required": [
        "type",
        "value"
      ]
    },
    "RuntimeVariableKind": {
      "type": "string",
      "enum": [
        "text",
        "number",
        "boolean",
        "list",
        "secret"
      ]
    }
  }
}
```

:::

### integrations.connect {#rpc-integrations-connect}

Descripción del contrato:

```text
Creates a webhook connection; the secret is returned once and is not stored by the host
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationConnectParams",
  "type": "object",
  "properties": {
    "label": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "label"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationConnectResult",
  "description": "The only reply that carries a secret. Callers must show it once and drop it.",
  "type": "object",
  "properties": {
    "connectionId": {
      "type": "string"
    },
    "provider": {
      "type": "string"
    },
    "label": {
      "type": "string"
    },
    "secret": {
      "type": "string"
    },
    "deliveryPath": {
      "type": "string"
    }
  },
  "required": [
    "connectionId",
    "provider",
    "label",
    "secret",
    "deliveryPath"
  ]
}
```

:::

### integrations.connections {#rpc-integrations-connections}

Descripción del contrato:

```text
Lists the Cloud integration connections owned by the signed-in account
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationConnectionList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/IntegrationConnection"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "IntegrationConnection": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "provider": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "createdAt": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "provider",
        "label",
        "status",
        "createdAt"
      ]
    }
  }
}
```

:::

### integrations.disconnect {#rpc-integrations-disconnect}

Descripción del contrato:

```text
Revokes a webhook connection; later deliveries are refused and stored events stay readable
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationDisconnectResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "status": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "status"
  ]
}
```

:::

### integrations.events {#rpc-integrations-events}

Descripción del contrato:

```text
Reads the newest webhook events of one owned connection, bounded to the reply budget
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "IntegrationEventList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/IntegrationEvent"
      }
    },
    "truncated": {
      "description": "True when older events were dropped to keep the reply within bounds.",
      "type": "boolean"
    }
  },
  "required": [
    "items",
    "truncated"
  ],
  "$defs": {
    "IntegrationEvent": {
      "type": "object",
      "properties": {
        "deliveryId": {
          "type": "string"
        },
        "receivedAt": {
          "type": "string"
        },
        "payload": true
      },
      "required": [
        "deliveryId",
        "receivedAt",
        "payload"
      ]
    }
  }
}
```

:::

### live.channels {#rpc-live-channels}

Descripción del contrato:

```text
Browses currently live rooms without connecting
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveChannelsParams",
  "type": "object",
  "properties": {
    "keyword": {
      "description": "Search hint; trimmed and capped by the host. Defaults to `live`.",
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "offset": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0,
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0,
      "default": null
    },
    "sessionCookie": {
      "description": "Optional signed-in session. Empty uses TikTok's guest session and is\nnever logged or returned.",
      "type": "string",
      "default": ""
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveChannelsResult",
  "description": "A bounded page of live rooms. `nextOffset` is absent when the page was\nempty; an empty page is not proof that nobody is broadcasting.",
  "type": "object",
  "properties": {
    "rooms": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/LiveChannel"
      }
    },
    "nextOffset": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint32",
      "minimum": 0
    },
    "fetchedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "source": {
      "type": "string"
    }
  },
  "required": [
    "rooms",
    "fetchedAt",
    "source"
  ],
  "$defs": {
    "LiveChannel": {
      "description": "One currently-live room returned by TikTok's browser-free live search.",
      "type": "object",
      "properties": {
        "uniqueId": {
          "type": "string"
        },
        "roomId": {
          "description": "Kept a string on purpose: TikTok room ids exceed the JavaScript safe\ninteger range and would be corrupted by a JSON number.",
          "type": "string"
        },
        "nickname": {
          "type": "string"
        },
        "title": {
          "type": "string"
        },
        "viewers": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "uniqueId",
        "roomId",
        "nickname",
        "title",
        "viewers"
      ]
    }
  }
}
```

:::

### live.connect {#rpc-live-connect}

Descripción del contrato:

```text
Connects the native TikTok live client
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveConnectParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": "string"
    },
    "sessionCookie": {
      "type": "string"
    },
    "roomId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "uniqueId",
    "sessionCookie"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveStatus",
  "type": "object",
  "properties": {
    "connected": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": [
        "string",
        "null"
      ]
    },
    "roomId": {
      "type": [
        "string",
        "null"
      ]
    },
    "connectionId": {
      "type": [
        "string",
        "null"
      ]
    },
    "native": {
      "type": "boolean"
    }
  },
  "required": [
    "connected",
    "native"
  ]
}
```

:::

### live.disconnect {#rpc-live-disconnect}

Descripción del contrato:

```text
Disconnects the live client
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveStatus",
  "type": "object",
  "properties": {
    "connected": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": [
        "string",
        "null"
      ]
    },
    "roomId": {
      "type": [
        "string",
        "null"
      ]
    },
    "connectionId": {
      "type": [
        "string",
        "null"
      ]
    },
    "native": {
      "type": "boolean"
    }
  },
  "required": [
    "connected",
    "native"
  ]
}
```

:::

### live.history {#rpc-live-history}

Descripción del contrato:

```text
Merged memory+disk live event history for investigations (includes decision-suppressed events)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveHistoryParams",
  "description": "Persisted live-history query (diagnostics): what actually arrived at the\nhost, including decision-suppressed events the feed never shows.",
  "type": "object",
  "properties": {
    "creator": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "kinds": {
      "type": [
        "array",
        "null"
      ],
      "items": {
        "type": "string"
      },
      "default": null
    },
    "author": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "text": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "sinceMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64",
      "default": null
    },
    "untilMs": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64",
      "default": null
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### live.history.stats {#rpc-live-history-stats}

Descripción del contrato:

```text
Live history recording coverage: memory depth, disk totals and writer counters
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### live.monitor.start {#rpc-live-monitor-start}

Descripción del contrato:

```text
Monitors a creator and connects when LIVE
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveMonitorStartParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": "string"
    },
    "sessionCookie": {
      "type": "string",
      "default": ""
    },
    "pollIntervalSeconds": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0,
      "default": null
    }
  },
  "required": [
    "uniqueId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveMonitorStatus",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": "string"
    },
    "phase": {
      "type": "string"
    },
    "pollIntervalSeconds": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "checks": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "failures": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "lastCheckedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "nextCheckAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "enabled",
    "uniqueId",
    "phase",
    "pollIntervalSeconds",
    "checks",
    "failures"
  ]
}
```

:::

### live.monitor.status {#rpc-live-monitor-status}

Descripción del contrato:

```text
Current native creator monitor state
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveMonitorStatus",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": "string"
    },
    "phase": {
      "type": "string"
    },
    "pollIntervalSeconds": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "checks": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "failures": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "lastCheckedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "nextCheckAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "enabled",
    "uniqueId",
    "phase",
    "pollIntervalSeconds",
    "checks",
    "failures"
  ]
}
```

:::

### live.monitor.stop {#rpc-live-monitor-stop}

Descripción del contrato:

```text
Stops monitoring and disconnects its LIVE session
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveMonitorStatus",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": "string"
    },
    "phase": {
      "type": "string"
    },
    "pollIntervalSeconds": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "checks": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "failures": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "lastCheckedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "nextCheckAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "enabled",
    "uniqueId",
    "phase",
    "pollIntervalSeconds",
    "checks",
    "failures"
  ]
}
```

:::

### live.pick {#rpc-live-pick}

Descripción del contrato:

```text
Connects to the top live room for a session cookie
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LivePickParams",
  "type": "object",
  "properties": {
    "sessionCookie": {
      "type": "string"
    }
  },
  "required": [
    "sessionCookie"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveStatus",
  "type": "object",
  "properties": {
    "connected": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": [
        "string",
        "null"
      ]
    },
    "roomId": {
      "type": [
        "string",
        "null"
      ]
    },
    "connectionId": {
      "type": [
        "string",
        "null"
      ]
    },
    "native": {
      "type": "boolean"
    }
  },
  "required": [
    "connected",
    "native"
  ]
}
```

:::

### live.status {#rpc-live-status}

Descripción del contrato:

```text
Live connection status
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "LiveStatus",
  "type": "object",
  "properties": {
    "connected": {
      "type": "boolean"
    },
    "uniqueId": {
      "type": [
        "string",
        "null"
      ]
    },
    "roomId": {
      "type": [
        "string",
        "null"
      ]
    },
    "connectionId": {
      "type": [
        "string",
        "null"
      ]
    },
    "native": {
      "type": "boolean"
    }
  },
  "required": [
    "connected",
    "native"
  ]
}
```

:::

### media.pick {#rpc-media-pick}

Descripción del contrato:

```text
Opens the native file dialog (desktop hosts only)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MediaPickParams",
  "type": "object",
  "properties": {
    "mode": {
      "anyOf": [
        {
          "$ref": "#/$defs/MediaPickerMode"
        },
        {
          "type": "null"
        }
      ],
      "default": null
    },
    "kind": {
      "anyOf": [
        {
          "$ref": "#/$defs/MediaKind"
        },
        {
          "type": "null"
        }
      ],
      "default": null
    },
    "title": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "initialDirectory": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "extensions": {
      "type": "array",
      "items": {
        "type": "string"
      },
      "default": []
    }
  },
  "$defs": {
    "MediaPickerMode": {
      "description": "Whether a picker selects a file or a directory, serialized in lowercase.",
      "oneOf": [
        {
          "description": "Select one file. The default.",
          "type": "string",
          "const": "file"
        },
        {
          "description": "Select one directory.",
          "type": "string",
          "const": "directory"
        }
      ]
    },
    "MediaKind": {
      "description": "Broad media category, serialized in kebab-case. Used to filter pickers\nand to describe a referenced file.",
      "oneOf": [
        {
          "description": "Sound files such as WAV or MP3. The default.",
          "type": "string",
          "const": "audio"
        },
        {
          "description": "Video files.",
          "type": "string",
          "const": "video"
        },
        {
          "description": "Still images.",
          "type": "string",
          "const": "image"
        },
        {
          "description": "Anything else.",
          "type": "string",
          "const": "other"
        }
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MediaPickResult",
  "type": "object",
  "properties": {
    "selection": {
      "anyOf": [
        {
          "$ref": "#/$defs/MediaSelection"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "$defs": {
    "MediaSelection": {
      "description": "What a picker returned. Serialized with a kebab-case `type` tag\n(`\"file\"` or `\"directory\"`).",
      "oneOf": [
        {
          "description": "A file was chosen.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "file"
            },
            "file": {
              "description": "The chosen file.",
              "$ref": "#/$defs/MediaFileRef"
            }
          },
          "required": [
            "type",
            "file"
          ]
        },
        {
          "description": "A directory was chosen.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "directory"
            },
            "directory": {
              "description": "The chosen directory.",
              "$ref": "#/$defs/MediaDirectoryRef"
            }
          },
          "required": [
            "type",
            "directory"
          ]
        }
      ]
    },
    "MediaFileRef": {
      "description": "Reference to an existing user file, as JSON. It carries the canonical\npath plus metadata, never the file bytes. Untrusted runtimes hand it back\nto the host capability broker instead of opening the path themselves.\nOnly `path` is required on the wire; the host fills in the rest.",
      "type": "object",
      "properties": {
        "referenceVersion": {
          "description": "Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.",
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 1
        },
        "path": {
          "description": "Canonical absolute path of the file, UTF-8.",
          "type": "string"
        },
        "directory": {
          "description": "Parent directory of `path`. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "name": {
          "description": "File name with extension. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "extension": {
          "description": "File extension without the dot. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "kind": {
          "description": "Media category the host classified the file as, if known.",
          "anyOf": [
            {
              "$ref": "#/$defs/MediaKind"
            },
            {
              "type": "null"
            }
          ],
          "default": null
        },
        "sizeBytes": {
          "description": "File size in bytes; `0` until the host fills it in.",
          "type": "integer",
          "format": "uint64",
          "minimum": 0,
          "default": 0
        },
        "modifiedAt": {
          "description": "Last modification time as milliseconds since the Unix epoch, if known.",
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "mimeType": {
          "description": "MIME type derived from the kind and extension, if known.",
          "type": [
            "string",
            "null"
          ],
          "default": null
        }
      },
      "required": [
        "path"
      ]
    },
    "MediaKind": {
      "description": "Broad media category, serialized in kebab-case. Used to filter pickers\nand to describe a referenced file.",
      "oneOf": [
        {
          "description": "Sound files such as WAV or MP3. The default.",
          "type": "string",
          "const": "audio"
        },
        {
          "description": "Video files.",
          "type": "string",
          "const": "video"
        },
        {
          "description": "Still images.",
          "type": "string",
          "const": "image"
        },
        {
          "description": "Anything else.",
          "type": "string",
          "const": "other"
        }
      ]
    },
    "MediaDirectoryRef": {
      "description": "Reference to an existing user directory, with the same rules as\n[`MediaFileRef`]: a canonical path the host re-validates before use.",
      "type": "object",
      "properties": {
        "referenceVersion": {
          "description": "Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.",
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 1
        },
        "path": {
          "description": "Canonical absolute path of the directory, UTF-8.",
          "type": "string"
        },
        "name": {
          "description": "Directory name; empty until the host fills it in.",
          "type": "string",
          "default": ""
        }
      },
      "required": [
        "path"
      ]
    }
  }
}
```

:::

### media.validate {#rpc-media-validate}

Descripción del contrato:

```text
Validates a media path and returns its canonical reference
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MediaValidateParams",
  "type": "object",
  "properties": {
    "path": {
      "type": "string"
    },
    "kind": {
      "anyOf": [
        {
          "$ref": "#/$defs/MediaKind"
        },
        {
          "type": "null"
        }
      ],
      "default": null
    }
  },
  "required": [
    "path"
  ],
  "$defs": {
    "MediaKind": {
      "description": "Broad media category, serialized in kebab-case. Used to filter pickers\nand to describe a referenced file.",
      "oneOf": [
        {
          "description": "Sound files such as WAV or MP3. The default.",
          "type": "string",
          "const": "audio"
        },
        {
          "description": "Video files.",
          "type": "string",
          "const": "video"
        },
        {
          "description": "Still images.",
          "type": "string",
          "const": "image"
        },
        {
          "description": "Anything else.",
          "type": "string",
          "const": "other"
        }
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MediaSelection",
  "description": "What a picker returned. Serialized with a kebab-case `type` tag\n(`\"file\"` or `\"directory\"`).",
  "oneOf": [
    {
      "description": "A file was chosen.",
      "type": "object",
      "properties": {
        "type": {
          "type": "string",
          "const": "file"
        },
        "file": {
          "description": "The chosen file.",
          "$ref": "#/$defs/MediaFileRef"
        }
      },
      "required": [
        "type",
        "file"
      ]
    },
    {
      "description": "A directory was chosen.",
      "type": "object",
      "properties": {
        "type": {
          "type": "string",
          "const": "directory"
        },
        "directory": {
          "description": "The chosen directory.",
          "$ref": "#/$defs/MediaDirectoryRef"
        }
      },
      "required": [
        "type",
        "directory"
      ]
    }
  ],
  "$defs": {
    "MediaFileRef": {
      "description": "Reference to an existing user file, as JSON. It carries the canonical\npath plus metadata, never the file bytes. Untrusted runtimes hand it back\nto the host capability broker instead of opening the path themselves.\nOnly `path` is required on the wire; the host fills in the rest.",
      "type": "object",
      "properties": {
        "referenceVersion": {
          "description": "Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.",
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 1
        },
        "path": {
          "description": "Canonical absolute path of the file, UTF-8.",
          "type": "string"
        },
        "directory": {
          "description": "Parent directory of `path`. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "name": {
          "description": "File name with extension. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "extension": {
          "description": "File extension without the dot. Empty until the host fills it in.",
          "type": "string",
          "default": ""
        },
        "kind": {
          "description": "Media category the host classified the file as, if known.",
          "anyOf": [
            {
              "$ref": "#/$defs/MediaKind"
            },
            {
              "type": "null"
            }
          ],
          "default": null
        },
        "sizeBytes": {
          "description": "File size in bytes; `0` until the host fills it in.",
          "type": "integer",
          "format": "uint64",
          "minimum": 0,
          "default": 0
        },
        "modifiedAt": {
          "description": "Last modification time as milliseconds since the Unix epoch, if known.",
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "mimeType": {
          "description": "MIME type derived from the kind and extension, if known.",
          "type": [
            "string",
            "null"
          ],
          "default": null
        }
      },
      "required": [
        "path"
      ]
    },
    "MediaKind": {
      "description": "Broad media category, serialized in kebab-case. Used to filter pickers\nand to describe a referenced file.",
      "oneOf": [
        {
          "description": "Sound files such as WAV or MP3. The default.",
          "type": "string",
          "const": "audio"
        },
        {
          "description": "Video files.",
          "type": "string",
          "const": "video"
        },
        {
          "description": "Still images.",
          "type": "string",
          "const": "image"
        },
        {
          "description": "Anything else.",
          "type": "string",
          "const": "other"
        }
      ]
    },
    "MediaDirectoryRef": {
      "description": "Reference to an existing user directory, with the same rules as\n[`MediaFileRef`]: a canonical path the host re-validates before use.",
      "type": "object",
      "properties": {
        "referenceVersion": {
          "description": "Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.",
          "type": "integer",
          "format": "uint32",
          "minimum": 0,
          "default": 1
        },
        "path": {
          "description": "Canonical absolute path of the directory, UTF-8.",
          "type": "string"
        },
        "name": {
          "description": "Directory name; empty until the host fills it in.",
          "type": "string",
          "default": ""
        }
      },
      "required": [
        "path"
      ]
    }
  }
}
```

:::

### plugins.action.execute {#rpc-plugins-action-execute}

Descripción del contrato:

```text
Executes one plugin action (dry run unless live is true)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginActionParams",
  "type": "object",
  "properties": {
    "actionType": {
      "type": "string"
    },
    "config": {
      "type": "object",
      "additionalProperties": true,
      "default": {}
    },
    "live": {
      "description": "Dry run by default; `live: true` performs the real execution.",
      "type": "boolean",
      "default": false
    },
    "pluginId": {
      "description": "Requesting plugin id. When present, the host verifies the action\nowner matches before executing (plugin UI broker scoping).",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "actionType"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginActionOutcome",
  "type": "object",
  "properties": {
    "actionType": {
      "type": "string"
    },
    "ok": {
      "type": "boolean"
    },
    "summary": {
      "type": "string"
    },
    "logs": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "durationMs": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    },
    "result": {
      "description": "Structured plugin-authored outcome for read-only status/inspection\nactions. Kept optional so existing callers and action results are\nunchanged."
    }
  },
  "required": [
    "actionType",
    "ok",
    "summary",
    "logs",
    "durationMs"
  ]
}
```

:::

### plugins.diagnostics {#rpc-plugins-diagnostics}

Descripción del contrato:

```text
In-memory plugin runtime diagnostics: last event, poll drops, hotkey sync state
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### plugins.disable {#rpc-plugins-disable}

Descripción del contrato:

```text
Stops a plugin runtime and marks it disabled
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.enable {#rpc-plugins-enable}

Descripción del contrato:

```text
Marks a plugin installed+enabled and starts its runtime
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.get {#rpc-plugins-get}

Descripción del contrato:

```text
One plugin summary by id
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginResult",
  "type": "object",
  "properties": {
    "plugin": true
  },
  "required": [
    "plugin"
  ]
}
```

:::

### plugins.health {#rpc-plugins-health}

Descripción del contrato:

```text
Probes a plugin health endpoint (schema v3 http.health)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginConnectionResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "ok": {
      "type": "boolean"
    },
    "latencyMs": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    },
    "details": {
      "type": [
        "string",
        "null"
      ]
    },
    "reachable": {
      "type": "boolean",
      "default": false
    },
    "gameplayReady": {
      "type": [
        "boolean",
        "null"
      ]
    },
    "serverInfo": true
  },
  "required": [
    "pluginId",
    "ok",
    "latencyMs"
  ]
}
```

:::

### plugins.install {#rpc-plugins-install}

Descripción del contrato:

```text
Installs a .plugin archive (identity comes from plugin.json)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginInstallParams",
  "type": "object",
  "properties": {
    "path": {
      "type": "string"
    },
    "replaceExisting": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "path"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginInstallResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "version": {
      "type": "string"
    },
    "directory": {
      "type": "string"
    },
    "replaced": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "version",
    "directory",
    "replaced"
  ]
}
```

:::

### plugins.install.set {#rpc-plugins-install-set}

Descripción del contrato:

```text
Logical installed-state toggle (never touches the filesystem)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginInstallSetParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "installed": {
      "type": "boolean"
    }
  },
  "required": [
    "pluginId",
    "installed"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.jobs.cancel {#rpc-plugins-jobs-cancel}

Descripción del contrato:

```text
Requests cancellation of a running plugin package job
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobParams",
  "type": "object",
  "properties": {
    "jobId": {
      "type": "string"
    }
  },
  "required": [
    "jobId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobCancelResult",
  "type": "object",
  "properties": {
    "cancelled": {
      "type": "boolean"
    }
  },
  "required": [
    "cancelled"
  ]
}
```

:::

### plugins.jobs.get {#rpc-plugins-jobs-get}

Descripción del contrato:

```text
One plugin package job
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobParams",
  "type": "object",
  "properties": {
    "jobId": {
      "type": "string"
    }
  },
  "required": [
    "jobId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobResult",
  "type": "object",
  "properties": {
    "job": {
      "$ref": "#/$defs/JobSnapshot"
    }
  },
  "required": [
    "job"
  ],
  "$defs": {
    "JobSnapshot": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/JobKind"
        },
        "pluginId": {
          "type": [
            "string",
            "null"
          ]
        },
        "spec": {
          "type": [
            "string",
            "null"
          ]
        },
        "fromVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "toVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "stage": {
          "$ref": "#/$defs/JobStage"
        },
        "status": {
          "$ref": "#/$defs/JobStatus"
        },
        "progress": {
          "anyOf": [
            {
              "$ref": "#/$defs/JobProgress"
            },
            {
              "type": "null"
            }
          ]
        },
        "error": {
          "anyOf": [
            {
              "$ref": "#/$defs/InstallError"
            },
            {
              "type": "null"
            }
          ]
        },
        "requiresAppRestart": {
          "description": "Native code was replaced: the app must restart for it to take effect.",
          "type": "boolean"
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "kind",
        "stage",
        "status",
        "requiresAppRestart",
        "createdAt",
        "updatedAt"
      ]
    },
    "JobKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "uninstall",
        "rollback"
      ]
    },
    "JobStage": {
      "type": "string",
      "enum": [
        "queued",
        "resolve",
        "download",
        "verify",
        "extract",
        "activate",
        "cleanup",
        "done"
      ]
    },
    "JobStatus": {
      "type": "string",
      "enum": [
        "queued",
        "running",
        "succeeded",
        "failed",
        "cancelled"
      ]
    },
    "JobProgress": {
      "type": "object",
      "properties": {
        "done": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "total": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "done"
      ]
    },
    "InstallError": {
      "type": "object",
      "properties": {
        "code": {
          "$ref": "#/$defs/InstallErrorCode"
        },
        "message": {
          "type": "string"
        },
        "details": true
      },
      "required": [
        "code",
        "message"
      ]
    },
    "InstallErrorCode": {
      "type": "string",
      "enum": [
        "already-installed",
        "not-installed",
        "not-found",
        "no-compatible-release",
        "download-failed",
        "digest-mismatch",
        "signature-required",
        "signature-invalid",
        "untrusted-publisher",
        "revoked",
        "invalid-package",
        "incompatible",
        "consent-required",
        "downgrade-blocked",
        "busy",
        "cancelled",
        "io-error",
        "unsupported"
      ]
    }
  }
}
```

:::

### plugins.jobs.list {#rpc-plugins-jobs-list}

Descripción del contrato:

```text
Recent plugin package jobs, newest first
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobListResult",
  "type": "object",
  "properties": {
    "jobs": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/JobSnapshot"
      }
    }
  },
  "required": [
    "jobs"
  ],
  "$defs": {
    "JobSnapshot": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/JobKind"
        },
        "pluginId": {
          "type": [
            "string",
            "null"
          ]
        },
        "spec": {
          "type": [
            "string",
            "null"
          ]
        },
        "fromVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "toVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "stage": {
          "$ref": "#/$defs/JobStage"
        },
        "status": {
          "$ref": "#/$defs/JobStatus"
        },
        "progress": {
          "anyOf": [
            {
              "$ref": "#/$defs/JobProgress"
            },
            {
              "type": "null"
            }
          ]
        },
        "error": {
          "anyOf": [
            {
              "$ref": "#/$defs/InstallError"
            },
            {
              "type": "null"
            }
          ]
        },
        "requiresAppRestart": {
          "description": "Native code was replaced: the app must restart for it to take effect.",
          "type": "boolean"
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "kind",
        "stage",
        "status",
        "requiresAppRestart",
        "createdAt",
        "updatedAt"
      ]
    },
    "JobKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "uninstall",
        "rollback"
      ]
    },
    "JobStage": {
      "type": "string",
      "enum": [
        "queued",
        "resolve",
        "download",
        "verify",
        "extract",
        "activate",
        "cleanup",
        "done"
      ]
    },
    "JobStatus": {
      "type": "string",
      "enum": [
        "queued",
        "running",
        "succeeded",
        "failed",
        "cancelled"
      ]
    },
    "JobProgress": {
      "type": "object",
      "properties": {
        "done": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "total": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "done"
      ]
    },
    "InstallError": {
      "type": "object",
      "properties": {
        "code": {
          "$ref": "#/$defs/InstallErrorCode"
        },
        "message": {
          "type": "string"
        },
        "details": true
      },
      "required": [
        "code",
        "message"
      ]
    },
    "InstallErrorCode": {
      "type": "string",
      "enum": [
        "already-installed",
        "not-installed",
        "not-found",
        "no-compatible-release",
        "download-failed",
        "digest-mismatch",
        "signature-required",
        "signature-invalid",
        "untrusted-publisher",
        "revoked",
        "invalid-package",
        "incompatible",
        "consent-required",
        "downgrade-blocked",
        "busy",
        "cancelled",
        "io-error",
        "unsupported"
      ]
    }
  }
}
```

:::

### plugins.list {#rpc-plugins-list}

Descripción del contrato:

```text
Safe plugin summaries (never includes settings values)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginListResult",
  "type": "object",
  "properties": {
    "plugins": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "plugins"
  ]
}
```

:::

### plugins.options {#rpc-plugins-options}

Descripción del contrato:

```text
Resolves action-type/field option documents
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginOptionsParams",
  "type": "object",
  "properties": {
    "source": {
      "type": "string"
    },
    "refresh": {
      "description": "Bypass the option cache for one read (manual Refresh, post-mutation\nre-read). Defaults to false: normal reads stay cached.",
      "type": "boolean",
      "default": false
    },
    "pluginId": {
      "description": "Requesting plugin id. When present, the host verifies the option\nsource owner matches before resolving (plugin UI broker scoping).",
      "type": [
        "string",
        "null"
      ]
    },
    "context": {
      "description": "Optional form context (flat scalars) rendered into the source's\ndeclared `params` templates. Bounded to 2 KiB serialized."
    }
  },
  "required": [
    "source"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginOptionsResult",
  "type": "object",
  "properties": {
    "source": {
      "type": "string"
    },
    "options": {
      "type": "array",
      "items": true
    },
    "selected": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "source",
    "options"
  ]
}
```

:::

### plugins.packages.inspect {#rpc-plugins-packages-inspect}

Descripción del contrato:

```text
Resolves, downloads, and verifies a package spec and returns its review (permissions, signature, consent token)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageInspectParams",
  "type": "object",
  "properties": {
    "spec": {
      "$ref": "#/$defs/PackageSpecInput"
    }
  },
  "required": [
    "spec"
  ],
  "$defs": {
    "PackageSpecInput": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            },
            "path": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "path"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "id": {
              "type": "string"
            },
            "version": {
              "type": [
                "string",
                "null"
              ]
            },
            "registry": {
              "type": [
                "string",
                "null"
              ]
            }
          },
          "required": [
            "kind",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "spec"
            },
            "spec": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "spec"
          ]
        }
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackagePreview",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "version": {
      "type": "string"
    },
    "description": {
      "type": [
        "string",
        "null"
      ]
    },
    "icon": {
      "type": [
        "string",
        "null"
      ]
    },
    "runtime": {
      "type": "string"
    },
    "securityModel": {
      "$ref": "#/$defs/SecurityModel"
    },
    "permissions": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "capabilities": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "size": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "digest": {
      "type": "string"
    },
    "origin": {
      "$ref": "#/$defs/PackageOrigin"
    },
    "signature": {
      "$ref": "#/$defs/SignatureState"
    },
    "incompatibility": true,
    "change": {
      "$ref": "#/$defs/ChangeKind"
    },
    "installedVersion": {
      "type": [
        "string",
        "null"
      ]
    },
    "permissionDiff": {
      "$ref": "#/$defs/PermissionDiff"
    },
    "requiresSideloadConsent": {
      "type": "boolean"
    },
    "requiresAppRestart": {
      "description": "True only when native code is involved: the host must be restarted for\nthe new library to be loaded. Otherwise UI reload / plugin restart /\nrescan are enough and the app keeps running.",
      "type": "boolean"
    },
    "metadata": true,
    "changelog": {
      "type": [
        "string",
        "null"
      ]
    },
    "consentToken": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "name",
    "version",
    "runtime",
    "securityModel",
    "permissions",
    "capabilities",
    "size",
    "digest",
    "origin",
    "signature",
    "change",
    "permissionDiff",
    "requiresSideloadConsent",
    "requiresAppRestart",
    "metadata",
    "consentToken"
  ],
  "$defs": {
    "SecurityModel": {
      "type": "string",
      "enum": [
        "trusted",
        "isolated",
        "sandboxed"
      ]
    },
    "PackageOrigin": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "registry": {
              "type": "string"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "registry",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "builtin"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "development"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "adopted"
            }
          },
          "required": [
            "kind"
          ]
        }
      ]
    },
    "SignatureState": {
      "type": "object",
      "properties": {
        "status": {
          "$ref": "#/$defs/SignatureStatus"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "keyId": {
          "type": [
            "string",
            "null"
          ]
        },
        "source": {
          "type": [
            "string",
            "null"
          ]
        },
        "reason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "status"
      ]
    },
    "SignatureStatus": {
      "type": "string",
      "enum": [
        "verified",
        "unsigned",
        "untrusted"
      ]
    },
    "ChangeKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "reinstall",
        "downgrade"
      ]
    },
    "PermissionDiff": {
      "type": "object",
      "properties": {
        "addedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "addedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "addedPermissions",
        "removedPermissions",
        "addedCapabilities",
        "removedCapabilities"
      ]
    }
  }
}
```

:::

### plugins.packages.install {#rpc-plugins-packages-install}

Descripción del contrato:

```text
Starts an install job for a reviewed package; the consent token comes from plugins.packages.inspect
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageInstallParams",
  "type": "object",
  "properties": {
    "spec": {
      "$ref": "#/$defs/PackageSpecInput"
    },
    "consentToken": {
      "type": "string"
    },
    "policy": {
      "anyOf": [
        {
          "$ref": "#/$defs/UpdatePolicy"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "spec",
    "consentToken"
  ],
  "$defs": {
    "PackageSpecInput": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            },
            "path": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "path"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "id": {
              "type": "string"
            },
            "version": {
              "type": [
                "string",
                "null"
              ]
            },
            "registry": {
              "type": [
                "string",
                "null"
              ]
            }
          },
          "required": [
            "kind",
            "id"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "spec"
            },
            "spec": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "spec"
          ]
        }
      ]
    },
    "UpdatePolicy": {
      "type": "object",
      "properties": {
        "channel": {
          "type": "string",
          "default": "stable"
        },
        "autoUpdate": {
          "$ref": "#/$defs/AutoUpdate",
          "default": "notify"
        },
        "pinned": {
          "type": "boolean",
          "default": false
        }
      }
    },
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobResult",
  "type": "object",
  "properties": {
    "job": {
      "$ref": "#/$defs/JobSnapshot"
    }
  },
  "required": [
    "job"
  ],
  "$defs": {
    "JobSnapshot": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/JobKind"
        },
        "pluginId": {
          "type": [
            "string",
            "null"
          ]
        },
        "spec": {
          "type": [
            "string",
            "null"
          ]
        },
        "fromVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "toVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "stage": {
          "$ref": "#/$defs/JobStage"
        },
        "status": {
          "$ref": "#/$defs/JobStatus"
        },
        "progress": {
          "anyOf": [
            {
              "$ref": "#/$defs/JobProgress"
            },
            {
              "type": "null"
            }
          ]
        },
        "error": {
          "anyOf": [
            {
              "$ref": "#/$defs/InstallError"
            },
            {
              "type": "null"
            }
          ]
        },
        "requiresAppRestart": {
          "description": "Native code was replaced: the app must restart for it to take effect.",
          "type": "boolean"
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "kind",
        "stage",
        "status",
        "requiresAppRestart",
        "createdAt",
        "updatedAt"
      ]
    },
    "JobKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "uninstall",
        "rollback"
      ]
    },
    "JobStage": {
      "type": "string",
      "enum": [
        "queued",
        "resolve",
        "download",
        "verify",
        "extract",
        "activate",
        "cleanup",
        "done"
      ]
    },
    "JobStatus": {
      "type": "string",
      "enum": [
        "queued",
        "running",
        "succeeded",
        "failed",
        "cancelled"
      ]
    },
    "JobProgress": {
      "type": "object",
      "properties": {
        "done": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "total": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "done"
      ]
    },
    "InstallError": {
      "type": "object",
      "properties": {
        "code": {
          "$ref": "#/$defs/InstallErrorCode"
        },
        "message": {
          "type": "string"
        },
        "details": true
      },
      "required": [
        "code",
        "message"
      ]
    },
    "InstallErrorCode": {
      "type": "string",
      "enum": [
        "already-installed",
        "not-installed",
        "not-found",
        "no-compatible-release",
        "download-failed",
        "digest-mismatch",
        "signature-required",
        "signature-invalid",
        "untrusted-publisher",
        "revoked",
        "invalid-package",
        "incompatible",
        "consent-required",
        "downgrade-blocked",
        "busy",
        "cancelled",
        "io-error",
        "unsupported"
      ]
    }
  }
}
```

:::

### plugins.packages.policy {#rpc-plugins-packages-policy}

Descripción del contrato:

```text
Updates a plugin's update channel, auto-update rule, or pin
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackagePolicyParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "channel": {
      "type": [
        "string",
        "null"
      ]
    },
    "autoUpdate": {
      "anyOf": [
        {
          "$ref": "#/$defs/AutoUpdate"
        },
        {
          "type": "null"
        }
      ]
    },
    "pinned": {
      "type": [
        "boolean",
        "null"
      ]
    }
  },
  "required": [
    "pluginId"
  ],
  "$defs": {
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ReceiptResult",
  "type": "object",
  "properties": {
    "receipt": {
      "$ref": "#/$defs/InstallReceipt"
    }
  },
  "required": [
    "receipt"
  ],
  "$defs": {
    "InstallReceipt": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "version": {
          "type": "string"
        },
        "origin": {
          "$ref": "#/$defs/PackageOrigin"
        },
        "archiveDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "cloudArtifact": {
          "anyOf": [
            {
              "$ref": "#/$defs/CloudArtifactIdentity"
            },
            {
              "type": "null"
            }
          ]
        },
        "signature": {
          "$ref": "#/$defs/SignatureState"
        },
        "runtime": {
          "type": "string"
        },
        "grantedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "grantedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "installedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "policy": {
          "$ref": "#/$defs/UpdatePolicy",
          "default": {
            "channel": "stable",
            "autoUpdate": "notify",
            "pinned": false
          }
        },
        "retained": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/RetainedVersion"
          },
          "default": []
        }
      },
      "required": [
        "id",
        "version",
        "origin",
        "signature",
        "runtime",
        "installedAt",
        "updatedAt"
      ]
    },
    "PackageOrigin": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "registry": {
              "type": "string"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "registry",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "builtin"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "development"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "adopted"
            }
          },
          "required": [
            "kind"
          ]
        }
      ]
    },
    "CloudArtifactIdentity": {
      "description": "Artifact provenance recorded by the trusted Cloud install path after its\nsigned metadata and current generation have been verified. Older receipts\nintentionally have no such proof and cannot infer it from today’s index.",
      "type": "object",
      "properties": {
        "target": {
          "type": "string"
        },
        "generation": {
          "description": "Decimal string preserves backend generation precision across clients.",
          "type": "string"
        }
      },
      "required": [
        "target",
        "generation"
      ]
    },
    "SignatureState": {
      "type": "object",
      "properties": {
        "status": {
          "$ref": "#/$defs/SignatureStatus"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "keyId": {
          "type": [
            "string",
            "null"
          ]
        },
        "source": {
          "type": [
            "string",
            "null"
          ]
        },
        "reason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "status"
      ]
    },
    "SignatureStatus": {
      "type": "string",
      "enum": [
        "verified",
        "unsigned",
        "untrusted"
      ]
    },
    "UpdatePolicy": {
      "type": "object",
      "properties": {
        "channel": {
          "type": "string",
          "default": "stable"
        },
        "autoUpdate": {
          "$ref": "#/$defs/AutoUpdate",
          "default": "notify"
        },
        "pinned": {
          "type": "boolean",
          "default": false
        }
      }
    },
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    },
    "RetainedVersion": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "retainedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "version",
        "retainedAt"
      ]
    }
  }
}
```

:::

### plugins.packages.receipts {#rpc-plugins-packages-receipts}

Descripción del contrato:

```text
Install receipts (origin, signature, granted access, update policy) for managed plugins
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ReceiptListResult",
  "type": "object",
  "properties": {
    "receipts": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/InstallReceipt"
      }
    }
  },
  "required": [
    "receipts"
  ],
  "$defs": {
    "InstallReceipt": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "version": {
          "type": "string"
        },
        "origin": {
          "$ref": "#/$defs/PackageOrigin"
        },
        "archiveDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "cloudArtifact": {
          "anyOf": [
            {
              "$ref": "#/$defs/CloudArtifactIdentity"
            },
            {
              "type": "null"
            }
          ]
        },
        "signature": {
          "$ref": "#/$defs/SignatureState"
        },
        "runtime": {
          "type": "string"
        },
        "grantedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "grantedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "installedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "policy": {
          "$ref": "#/$defs/UpdatePolicy",
          "default": {
            "channel": "stable",
            "autoUpdate": "notify",
            "pinned": false
          }
        },
        "retained": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/RetainedVersion"
          },
          "default": []
        }
      },
      "required": [
        "id",
        "version",
        "origin",
        "signature",
        "runtime",
        "installedAt",
        "updatedAt"
      ]
    },
    "PackageOrigin": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "registry": {
              "type": "string"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "registry",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "builtin"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "development"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "adopted"
            }
          },
          "required": [
            "kind"
          ]
        }
      ]
    },
    "CloudArtifactIdentity": {
      "description": "Artifact provenance recorded by the trusted Cloud install path after its\nsigned metadata and current generation have been verified. Older receipts\nintentionally have no such proof and cannot infer it from today’s index.",
      "type": "object",
      "properties": {
        "target": {
          "type": "string"
        },
        "generation": {
          "description": "Decimal string preserves backend generation precision across clients.",
          "type": "string"
        }
      },
      "required": [
        "target",
        "generation"
      ]
    },
    "SignatureState": {
      "type": "object",
      "properties": {
        "status": {
          "$ref": "#/$defs/SignatureStatus"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "keyId": {
          "type": [
            "string",
            "null"
          ]
        },
        "source": {
          "type": [
            "string",
            "null"
          ]
        },
        "reason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "status"
      ]
    },
    "SignatureStatus": {
      "type": "string",
      "enum": [
        "verified",
        "unsigned",
        "untrusted"
      ]
    },
    "UpdatePolicy": {
      "type": "object",
      "properties": {
        "channel": {
          "type": "string",
          "default": "stable"
        },
        "autoUpdate": {
          "$ref": "#/$defs/AutoUpdate",
          "default": "notify"
        },
        "pinned": {
          "type": "boolean",
          "default": false
        }
      }
    },
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    },
    "RetainedVersion": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "retainedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "version",
        "retainedAt"
      ]
    }
  }
}
```

:::

### plugins.packages.rollback {#rpc-plugins-packages-rollback}

Descripción del contrato:

```text
Restores a retained previous version of a plugin and pins it
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageRollbackParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "version": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobResult",
  "type": "object",
  "properties": {
    "job": {
      "$ref": "#/$defs/JobSnapshot"
    }
  },
  "required": [
    "job"
  ],
  "$defs": {
    "JobSnapshot": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/JobKind"
        },
        "pluginId": {
          "type": [
            "string",
            "null"
          ]
        },
        "spec": {
          "type": [
            "string",
            "null"
          ]
        },
        "fromVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "toVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "stage": {
          "$ref": "#/$defs/JobStage"
        },
        "status": {
          "$ref": "#/$defs/JobStatus"
        },
        "progress": {
          "anyOf": [
            {
              "$ref": "#/$defs/JobProgress"
            },
            {
              "type": "null"
            }
          ]
        },
        "error": {
          "anyOf": [
            {
              "$ref": "#/$defs/InstallError"
            },
            {
              "type": "null"
            }
          ]
        },
        "requiresAppRestart": {
          "description": "Native code was replaced: the app must restart for it to take effect.",
          "type": "boolean"
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "kind",
        "stage",
        "status",
        "requiresAppRestart",
        "createdAt",
        "updatedAt"
      ]
    },
    "JobKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "uninstall",
        "rollback"
      ]
    },
    "JobStage": {
      "type": "string",
      "enum": [
        "queued",
        "resolve",
        "download",
        "verify",
        "extract",
        "activate",
        "cleanup",
        "done"
      ]
    },
    "JobStatus": {
      "type": "string",
      "enum": [
        "queued",
        "running",
        "succeeded",
        "failed",
        "cancelled"
      ]
    },
    "JobProgress": {
      "type": "object",
      "properties": {
        "done": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "total": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "done"
      ]
    },
    "InstallError": {
      "type": "object",
      "properties": {
        "code": {
          "$ref": "#/$defs/InstallErrorCode"
        },
        "message": {
          "type": "string"
        },
        "details": true
      },
      "required": [
        "code",
        "message"
      ]
    },
    "InstallErrorCode": {
      "type": "string",
      "enum": [
        "already-installed",
        "not-installed",
        "not-found",
        "no-compatible-release",
        "download-failed",
        "digest-mismatch",
        "signature-required",
        "signature-invalid",
        "untrusted-publisher",
        "revoked",
        "invalid-package",
        "incompatible",
        "consent-required",
        "downgrade-blocked",
        "busy",
        "cancelled",
        "io-error",
        "unsupported"
      ]
    }
  }
}
```

:::

### plugins.packages.update {#rpc-plugins-packages-update}

Descripción del contrato:

```text
Starts an update job for a registry plugin; omitting the consent token only applies updates that add no access
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackageUpdateParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "version": {
      "type": [
        "string",
        "null"
      ]
    },
    "consentToken": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "JobResult",
  "type": "object",
  "properties": {
    "job": {
      "$ref": "#/$defs/JobSnapshot"
    }
  },
  "required": [
    "job"
  ],
  "$defs": {
    "JobSnapshot": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "kind": {
          "$ref": "#/$defs/JobKind"
        },
        "pluginId": {
          "type": [
            "string",
            "null"
          ]
        },
        "spec": {
          "type": [
            "string",
            "null"
          ]
        },
        "fromVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "toVersion": {
          "type": [
            "string",
            "null"
          ]
        },
        "stage": {
          "$ref": "#/$defs/JobStage"
        },
        "status": {
          "$ref": "#/$defs/JobStatus"
        },
        "progress": {
          "anyOf": [
            {
              "$ref": "#/$defs/JobProgress"
            },
            {
              "type": "null"
            }
          ]
        },
        "error": {
          "anyOf": [
            {
              "$ref": "#/$defs/InstallError"
            },
            {
              "type": "null"
            }
          ]
        },
        "requiresAppRestart": {
          "description": "Native code was replaced: the app must restart for it to take effect.",
          "type": "boolean"
        },
        "createdAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "kind",
        "stage",
        "status",
        "requiresAppRestart",
        "createdAt",
        "updatedAt"
      ]
    },
    "JobKind": {
      "type": "string",
      "enum": [
        "install",
        "update",
        "uninstall",
        "rollback"
      ]
    },
    "JobStage": {
      "type": "string",
      "enum": [
        "queued",
        "resolve",
        "download",
        "verify",
        "extract",
        "activate",
        "cleanup",
        "done"
      ]
    },
    "JobStatus": {
      "type": "string",
      "enum": [
        "queued",
        "running",
        "succeeded",
        "failed",
        "cancelled"
      ]
    },
    "JobProgress": {
      "type": "object",
      "properties": {
        "done": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "total": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "done"
      ]
    },
    "InstallError": {
      "type": "object",
      "properties": {
        "code": {
          "$ref": "#/$defs/InstallErrorCode"
        },
        "message": {
          "type": "string"
        },
        "details": true
      },
      "required": [
        "code",
        "message"
      ]
    },
    "InstallErrorCode": {
      "type": "string",
      "enum": [
        "already-installed",
        "not-installed",
        "not-found",
        "no-compatible-release",
        "download-failed",
        "digest-mismatch",
        "signature-required",
        "signature-invalid",
        "untrusted-publisher",
        "revoked",
        "invalid-package",
        "incompatible",
        "consent-required",
        "downgrade-blocked",
        "busy",
        "cancelled",
        "io-error",
        "unsupported"
      ]
    }
  }
}
```

:::

### plugins.packages.versions {#rpc-plugins-packages-versions}

Descripción del contrato:

```text
Installed, retained, and registry-available versions of one plugin
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackagePluginParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginVersions",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "installed": {
      "type": [
        "string",
        "null"
      ]
    },
    "receipt": {
      "anyOf": [
        {
          "$ref": "#/$defs/InstallReceipt"
        },
        {
          "type": "null"
        }
      ]
    },
    "retained": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/RetainedVersion"
      }
    },
    "registry": {
      "type": [
        "string",
        "null"
      ]
    },
    "available": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/AvailableRelease"
      }
    },
    "registryError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "id",
    "retained",
    "available"
  ],
  "$defs": {
    "InstallReceipt": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "version": {
          "type": "string"
        },
        "origin": {
          "$ref": "#/$defs/PackageOrigin"
        },
        "archiveDigest": {
          "type": [
            "string",
            "null"
          ]
        },
        "cloudArtifact": {
          "anyOf": [
            {
              "$ref": "#/$defs/CloudArtifactIdentity"
            },
            {
              "type": "null"
            }
          ]
        },
        "signature": {
          "$ref": "#/$defs/SignatureState"
        },
        "runtime": {
          "type": "string"
        },
        "grantedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "grantedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "installedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "policy": {
          "$ref": "#/$defs/UpdatePolicy",
          "default": {
            "channel": "stable",
            "autoUpdate": "notify",
            "pinned": false
          }
        },
        "retained": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/RetainedVersion"
          },
          "default": []
        }
      },
      "required": [
        "id",
        "version",
        "origin",
        "signature",
        "runtime",
        "installedAt",
        "updatedAt"
      ]
    },
    "PackageOrigin": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "registry"
            },
            "registry": {
              "type": "string"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "registry",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "url"
            },
            "url": {
              "type": "string"
            }
          },
          "required": [
            "kind",
            "url"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "file"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "builtin"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "development"
            }
          },
          "required": [
            "kind"
          ]
        },
        {
          "type": "object",
          "properties": {
            "kind": {
              "type": "string",
              "const": "adopted"
            }
          },
          "required": [
            "kind"
          ]
        }
      ]
    },
    "CloudArtifactIdentity": {
      "description": "Artifact provenance recorded by the trusted Cloud install path after its\nsigned metadata and current generation have been verified. Older receipts\nintentionally have no such proof and cannot infer it from today’s index.",
      "type": "object",
      "properties": {
        "target": {
          "type": "string"
        },
        "generation": {
          "description": "Decimal string preserves backend generation precision across clients.",
          "type": "string"
        }
      },
      "required": [
        "target",
        "generation"
      ]
    },
    "SignatureState": {
      "type": "object",
      "properties": {
        "status": {
          "$ref": "#/$defs/SignatureStatus"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "keyId": {
          "type": [
            "string",
            "null"
          ]
        },
        "source": {
          "type": [
            "string",
            "null"
          ]
        },
        "reason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "status"
      ]
    },
    "SignatureStatus": {
      "type": "string",
      "enum": [
        "verified",
        "unsigned",
        "untrusted"
      ]
    },
    "UpdatePolicy": {
      "type": "object",
      "properties": {
        "channel": {
          "type": "string",
          "default": "stable"
        },
        "autoUpdate": {
          "$ref": "#/$defs/AutoUpdate",
          "default": "notify"
        },
        "pinned": {
          "type": "boolean",
          "default": false
        }
      }
    },
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    },
    "RetainedVersion": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "retainedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "version",
        "retainedAt"
      ]
    },
    "AvailableRelease": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "channel": {
          "type": "string"
        },
        "publishedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "yanked": {
          "type": "boolean"
        },
        "advisory": {
          "anyOf": [
            {
              "$ref": "#/$defs/Advisory"
            },
            {
              "type": "null"
            }
          ]
        },
        "compatible": {
          "type": "boolean"
        },
        "liveStatus": {
          "$ref": "#/$defs/LiveReleaseStatus",
          "default": "unknown"
        },
        "changelog": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "version",
        "channel",
        "publishedAt",
        "yanked",
        "compatible"
      ]
    },
    "Advisory": {
      "type": "object",
      "properties": {
        "severity": {
          "$ref": "#/$defs/AdvisorySeverity"
        },
        "message": {
          "type": "string"
        },
        "url": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "severity",
        "message"
      ]
    },
    "AdvisorySeverity": {
      "type": "string",
      "enum": [
        "low",
        "moderate",
        "high",
        "critical"
      ]
    },
    "LiveReleaseStatus": {
      "description": "Current Cloud status of the exact host artifact, separate from the\nimmutable signed snapshot. `Unknown` never authorizes installation.",
      "type": "string",
      "enum": [
        "unknown",
        "approved",
        "yanked",
        "key-revoked",
        "publisher-unapproved",
        "advisory",
        "incompatible"
      ]
    }
  }
}
```

:::

### plugins.rescan {#rpc-plugins-rescan}

Descripción del contrato:

```text
Re-reads plugin manifests from disk and refreshes the derived pages and behavior snapshot
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginRescanResult",
  "description": "Outcome of a trusted catalog refresh. The counts make a rescan observable\nwhen a manifest edit is supposed to add or change a sidebar page.",
  "type": "object",
  "properties": {
    "pluginCount": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pageCount": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "registryRevision": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "pluginCount",
    "pageCount",
    "registryRevision"
  ]
}
```

:::

### plugins.restart {#rpc-plugins-restart}

Descripción del contrato:

```text
Rescans manifests and restarts one plugin runtime without restarting the app
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginRescanResult",
  "description": "Outcome of a trusted catalog refresh. The counts make a rescan observable\nwhen a manifest edit is supposed to add or change a sidebar page.",
  "type": "object",
  "properties": {
    "pluginCount": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pageCount": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "registryRevision": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "pluginCount",
    "pageCount",
    "registryRevision"
  ]
}
```

:::

### plugins.settings.get {#rpc-plugins-settings-get}

Descripción del contrato:

```text
Plugin settings schema plus redacted values
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsGet",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "schema": true,
    "uiHints": true,
    "values": {
      "type": "object",
      "additionalProperties": true
    }
  },
  "required": [
    "pluginId",
    "schema",
    "values"
  ]
}
```

:::

### plugins.settings.reset {#rpc-plugins-settings-reset}

Descripción del contrato:

```text
Deletes stored settings so schema defaults apply again
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsGet",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "schema": true,
    "uiHints": true,
    "values": {
      "type": "object",
      "additionalProperties": true
    }
  },
  "required": [
    "pluginId",
    "schema",
    "values"
  ]
}
```

:::

### plugins.settings.set {#rpc-plugins-settings-set}

Descripción del contrato:

```text
Updates plugin settings (placeholder preserves stored secrets)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsSet",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "values": {
      "type": "object",
      "additionalProperties": true
    }
  },
  "required": [
    "pluginId",
    "values"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginSettingsResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "schema": true,
    "uiHints": true,
    "values": {
      "type": "object",
      "additionalProperties": true
    }
  },
  "required": [
    "pluginId",
    "schema",
    "values"
  ]
}
```

:::

### plugins.start {#rpc-plugins-start}

Descripción del contrato:

```text
Starts a plugin runtime without changing persisted state
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.stop {#rpc-plugins-stop}

Descripción del contrato:

```text
Stops a plugin runtime without changing persisted state
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.token.import {#rpc-plugins-token-import}

Descripción del contrato:

```text
Imports a secret token from a user-selected local configuration via the native picker
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginTokenImportParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "mode": {
      "type": "string",
      "default": "file"
    },
    "candidateId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TokenImportResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "ok": {
      "type": "boolean"
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    },
    "candidates": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TokenImportCandidate"
      }
    }
  },
  "required": [
    "pluginId",
    "ok"
  ],
  "$defs": {
    "TokenImportCandidate": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "label"
      ]
    }
  }
}
```

:::

### plugins.token.provision {#rpc-plugins-token-provision}

Descripción del contrato:

```text
Mints an API token via the plugin provisioning flow (password is used once, never stored)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginProvisionParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "username": {
      "type": "string"
    },
    "password": {
      "type": "string"
    }
  },
  "required": [
    "pluginId",
    "username",
    "password"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginProvisionResult",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "ok": {
      "type": "boolean"
    },
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "pluginId",
    "ok"
  ]
}
```

:::

### plugins.ui-changed {#rpc-plugins-ui-changed}

Descripción del contrato:

```text
Publishes plugin.ui-changed so open webview frames reload rebuilt UI assets (dev-loop hook)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.ui.assets {#rpc-plugins-ui-assets}

Descripción del contrato:

```text
Validated plugin UI assets for local transports
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginUiAssetsResult",
  "description": "Validated UI asset root for trusted local transport adapters, not a file API.",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "assetRoot": {
      "type": "string"
    },
    "entryFile": {
      "type": "string"
    },
    "pageIds": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "styleCache": {
      "description": "Install-time compiled-artifact cache (`__tiktools/sfc/**`, scoped\nstylesheets). Local transports serve host resources from here; the\ndesktop asset server resolves the same directory through core.",
      "type": "string",
      "default": ""
    }
  },
  "required": [
    "pluginId",
    "assetRoot",
    "entryFile",
    "pageIds"
  ]
}
```

:::

### plugins.ui.styles {#rpc-plugins-ui-styles}

Descripción del contrato:

```text
Validated scoped stylesheet artifact for a host-rendered declarative plugin page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginIdParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginUiStyles",
  "description": "Compiled scoped stylesheet artifact for a host-rendered plugin page.\n`None` means no valid scoped artifact exists (for example because the\npackage has no styles or the cache predates host-document scoping).",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "css": {
      "type": [
        "string",
        "null"
      ]
    },
    "fingerprint": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

### plugins.uninstall {#rpc-plugins-uninstall}

Descripción del contrato:

```text
Removes a user-installed plugin package, its retained versions, and optionally its data
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PluginUninstallParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "purgeData": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "pluginId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### plugins.updates.check {#rpc-plugins-updates-check}

Descripción del contrato:

```text
Checks registries for plugin updates and advisories, applying permitted automatic updates
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "UpdateReport",
  "type": "object",
  "properties": {
    "updates": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/UpdateInfo"
      }
    },
    "checkedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "errors": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "updates",
    "checkedAt"
  ],
  "$defs": {
    "UpdateInfo": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "registry": {
          "type": "string"
        },
        "current": {
          "type": "string"
        },
        "latest": {
          "type": [
            "string",
            "null"
          ]
        },
        "kind": {
          "anyOf": [
            {
              "$ref": "#/$defs/UpdateKind"
            },
            {
              "type": "null"
            }
          ]
        },
        "channel": {
          "type": "string"
        },
        "pinned": {
          "type": "boolean"
        },
        "permissionDiff": {
          "$ref": "#/$defs/PermissionDiff"
        },
        "advisory": {
          "anyOf": [
            {
              "$ref": "#/$defs/Advisory"
            },
            {
              "type": "null"
            }
          ]
        },
        "changelog": {
          "type": [
            "string",
            "null"
          ]
        },
        "autoApplicable": {
          "type": "boolean"
        },
        "currentStatus": {
          "$ref": "#/$defs/LiveReleaseStatus",
          "default": "unknown"
        },
        "latestStatus": {
          "$ref": "#/$defs/LiveReleaseStatus",
          "default": "unknown"
        }
      },
      "required": [
        "id",
        "registry",
        "current",
        "channel",
        "pinned",
        "permissionDiff",
        "autoApplicable"
      ]
    },
    "UpdateKind": {
      "type": "string",
      "enum": [
        "patch",
        "minor",
        "major",
        "prerelease"
      ]
    },
    "PermissionDiff": {
      "type": "object",
      "properties": {
        "addedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "addedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "addedPermissions",
        "removedPermissions",
        "addedCapabilities",
        "removedCapabilities"
      ]
    },
    "Advisory": {
      "type": "object",
      "properties": {
        "severity": {
          "$ref": "#/$defs/AdvisorySeverity"
        },
        "message": {
          "type": "string"
        },
        "url": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "severity",
        "message"
      ]
    },
    "AdvisorySeverity": {
      "type": "string",
      "enum": [
        "low",
        "moderate",
        "high",
        "critical"
      ]
    },
    "LiveReleaseStatus": {
      "description": "Current Cloud status of the exact host artifact, separate from the\nimmutable signed snapshot. `Unknown` never authorizes installation.",
      "type": "string",
      "enum": [
        "unknown",
        "approved",
        "yanked",
        "key-revoked",
        "publisher-unapproved",
        "advisory",
        "incompatible"
      ]
    }
  }
}
```

:::

### plugins.updates.list {#rpc-plugins-updates-list}

Descripción del contrato:

```text
The most recent plugin update report
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "UpdateReport",
  "type": "object",
  "properties": {
    "updates": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/UpdateInfo"
      }
    },
    "checkedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "errors": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "updates",
    "checkedAt"
  ],
  "$defs": {
    "UpdateInfo": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "registry": {
          "type": "string"
        },
        "current": {
          "type": "string"
        },
        "latest": {
          "type": [
            "string",
            "null"
          ]
        },
        "kind": {
          "anyOf": [
            {
              "$ref": "#/$defs/UpdateKind"
            },
            {
              "type": "null"
            }
          ]
        },
        "channel": {
          "type": "string"
        },
        "pinned": {
          "type": "boolean"
        },
        "permissionDiff": {
          "$ref": "#/$defs/PermissionDiff"
        },
        "advisory": {
          "anyOf": [
            {
              "$ref": "#/$defs/Advisory"
            },
            {
              "type": "null"
            }
          ]
        },
        "changelog": {
          "type": [
            "string",
            "null"
          ]
        },
        "autoApplicable": {
          "type": "boolean"
        },
        "currentStatus": {
          "$ref": "#/$defs/LiveReleaseStatus",
          "default": "unknown"
        },
        "latestStatus": {
          "$ref": "#/$defs/LiveReleaseStatus",
          "default": "unknown"
        }
      },
      "required": [
        "id",
        "registry",
        "current",
        "channel",
        "pinned",
        "permissionDiff",
        "autoApplicable"
      ]
    },
    "UpdateKind": {
      "type": "string",
      "enum": [
        "patch",
        "minor",
        "major",
        "prerelease"
      ]
    },
    "PermissionDiff": {
      "type": "object",
      "properties": {
        "addedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedPermissions": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "addedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "removedCapabilities": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "addedPermissions",
        "removedPermissions",
        "addedCapabilities",
        "removedCapabilities"
      ]
    },
    "Advisory": {
      "type": "object",
      "properties": {
        "severity": {
          "$ref": "#/$defs/AdvisorySeverity"
        },
        "message": {
          "type": "string"
        },
        "url": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "severity",
        "message"
      ]
    },
    "AdvisorySeverity": {
      "type": "string",
      "enum": [
        "low",
        "moderate",
        "high",
        "critical"
      ]
    },
    "LiveReleaseStatus": {
      "description": "Current Cloud status of the exact host artifact, separate from the\nimmutable signed snapshot. `Unknown` never authorizes installation.",
      "type": "string",
      "enum": [
        "unknown",
        "approved",
        "yanked",
        "key-revoked",
        "publisher-unapproved",
        "advisory",
        "incompatible"
      ]
    }
  }
}
```

:::

### points.adjust {#rpc-points-adjust}

Descripción del contrato:

```text
Manual points adjustment (creates the viewer record if missing)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"additive","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsAdjustParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": "string"
    },
    "delta": {
      "type": "number",
      "format": "double"
    },
    "expectedCurrency": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "uniqueId",
    "delta"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointAward",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": "string"
    },
    "delta": {
      "type": "number",
      "format": "double"
    },
    "totalPoints": {
      "type": "number",
      "format": "double"
    },
    "level": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "currencyName": {
      "type": "string"
    }
  },
  "required": [
    "uniqueId",
    "delta",
    "totalPoints",
    "level",
    "currencyName"
  ]
}
```

:::

### points.config.get {#rpc-points-config-get}

Descripción del contrato:

```text
Current points configuration
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsConfig",
  "type": "object",
  "properties": {
    "currencyName": {
      "type": "string"
    },
    "pointsPerCoin": {
      "type": "number",
      "format": "double"
    },
    "pointsPerCoinEnabled": {
      "type": "boolean"
    },
    "pointsPerShare": {
      "type": "number",
      "format": "double"
    },
    "pointsPerShareEnabled": {
      "type": "boolean"
    },
    "pointsPerChat": {
      "type": "number",
      "format": "double"
    },
    "pointsPerChatEnabled": {
      "type": "boolean"
    },
    "pointsPerLike": {
      "type": "number",
      "format": "double"
    },
    "pointsPerLikeEnabled": {
      "type": "boolean"
    },
    "pointsPerFollow": {
      "type": "number",
      "format": "double"
    },
    "pointsPerFollowEnabled": {
      "type": "boolean"
    },
    "pointsPerJoin": {
      "type": "number",
      "format": "double"
    },
    "pointsPerJoinEnabled": {
      "type": "boolean"
    },
    "subBonusMultiplier": {
      "type": "number",
      "format": "double"
    },
    "pointsPerLevel": {
      "type": "number",
      "format": "double"
    }
  },
  "required": [
    "currencyName",
    "pointsPerCoin",
    "pointsPerCoinEnabled",
    "pointsPerShare",
    "pointsPerShareEnabled",
    "pointsPerChat",
    "pointsPerChatEnabled",
    "pointsPerLike",
    "pointsPerLikeEnabled",
    "pointsPerFollow",
    "pointsPerFollowEnabled",
    "pointsPerJoin",
    "pointsPerJoinEnabled",
    "subBonusMultiplier",
    "pointsPerLevel"
  ]
}
```

:::

### points.config.set {#rpc-points-config-set}

Descripción del contrato:

```text
Updates points configuration (partial object)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PartialPointsConfig",
  "type": "object",
  "properties": {
    "currencyName": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "pointsPerCoin": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerCoinEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "pointsPerShare": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerShareEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "pointsPerChat": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerChatEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "pointsPerLike": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerLikeEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "pointsPerFollow": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerFollowEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "pointsPerJoin": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerJoinEnabled": {
      "type": [
        "boolean",
        "null"
      ],
      "default": null
    },
    "subBonusMultiplier": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    },
    "pointsPerLevel": {
      "type": [
        "number",
        "null"
      ],
      "format": "double",
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsConfig",
  "type": "object",
  "properties": {
    "currencyName": {
      "type": "string"
    },
    "pointsPerCoin": {
      "type": "number",
      "format": "double"
    },
    "pointsPerCoinEnabled": {
      "type": "boolean"
    },
    "pointsPerShare": {
      "type": "number",
      "format": "double"
    },
    "pointsPerShareEnabled": {
      "type": "boolean"
    },
    "pointsPerChat": {
      "type": "number",
      "format": "double"
    },
    "pointsPerChatEnabled": {
      "type": "boolean"
    },
    "pointsPerLike": {
      "type": "number",
      "format": "double"
    },
    "pointsPerLikeEnabled": {
      "type": "boolean"
    },
    "pointsPerFollow": {
      "type": "number",
      "format": "double"
    },
    "pointsPerFollowEnabled": {
      "type": "boolean"
    },
    "pointsPerJoin": {
      "type": "number",
      "format": "double"
    },
    "pointsPerJoinEnabled": {
      "type": "boolean"
    },
    "subBonusMultiplier": {
      "type": "number",
      "format": "double"
    },
    "pointsPerLevel": {
      "type": "number",
      "format": "double"
    }
  },
  "required": [
    "currencyName",
    "pointsPerCoin",
    "pointsPerCoinEnabled",
    "pointsPerShare",
    "pointsPerShareEnabled",
    "pointsPerChat",
    "pointsPerChatEnabled",
    "pointsPerLike",
    "pointsPerLikeEnabled",
    "pointsPerFollow",
    "pointsPerFollowEnabled",
    "pointsPerJoin",
    "pointsPerJoinEnabled",
    "subBonusMultiplier",
    "pointsPerLevel"
  ]
}
```

:::

### points.info {#rpc-points-info}

Descripción del contrato:

```text
Points unit label for confirmation; no earning configuration
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsInfo",
  "type": "object",
  "properties": {
    "currencyName": {
      "type": "string"
    }
  },
  "required": [
    "currencyName"
  ]
}
```

:::

### points.leaderboard {#rpc-points-leaderboard}

Descripción del contrato:

```text
Points leaderboard, highest first
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsLeaderboardParams",
  "type": "object",
  "properties": {
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64",
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsLeaderboardResult",
  "type": "object",
  "properties": {
    "viewers": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "viewers"
  ]
}
```

:::

### points.reset {#rpc-points-reset}

Descripción del contrato:

```text
Resets points for one viewer, or all viewers when uniqueId is omitted
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsResetParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### points.view {#rpc-points-view}

Descripción del contrato:

```text
Committed bounded leaderboard and selected viewer
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsViewParams",
  "type": "object",
  "properties": {
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64",
      "default": null
    },
    "uniqueId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsViewResult",
  "type": "object",
  "properties": {
    "currencyName": {
      "type": "string"
    },
    "viewers": {
      "type": "array",
      "items": true
    },
    "selectedId": {
      "type": [
        "string",
        "null"
      ]
    },
    "selected": true
  },
  "required": [
    "currencyName",
    "viewers"
  ]
}
```

:::

### points.viewer.get {#rpc-points-viewer-get}

Descripción del contrato:

```text
One viewer points record by uniqueId
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsViewerParams",
  "type": "object",
  "properties": {
    "uniqueId": {
      "type": "string"
    }
  },
  "required": [
    "uniqueId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PointsViewerResult",
  "type": "object",
  "properties": {
    "viewer": true
  },
  "required": [
    "viewer"
  ]
}
```

:::

### processors.list {#rpc-processors-list}

Descripción del contrato:

```text
Indexed event processors
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ProcessorListResult",
  "type": "object",
  "properties": {
    "processors": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "processors"
  ]
}
```

:::

### processors.status {#rpc-processors-status}

Descripción del contrato:

```text
Processor health and metrics snapshot
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ProcessorStatusResult",
  "type": "object",
  "properties": {
    "processors": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/ProcessorStatusEntry"
      }
    }
  },
  "required": [
    "processors"
  ],
  "$defs": {
    "ProcessorStatusEntry": {
      "type": "object",
      "properties": {
        "pluginId": {
          "type": "string"
        },
        "processorId": {
          "type": "string"
        },
        "eventTypes": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "timeoutMs": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "priority": {
          "type": "integer",
          "format": "int64"
        },
        "status": {
          "type": "string"
        },
        "metrics": {
          "$ref": "#/$defs/ProcessorStatusMetrics"
        }
      },
      "required": [
        "pluginId",
        "processorId",
        "eventTypes",
        "timeoutMs",
        "priority",
        "status",
        "metrics"
      ]
    },
    "ProcessorStatusMetrics": {
      "description": "Typed health/metrics snapshot. The RPC shape is identical to the\nfrontend `ProcessorStatusEntry`: `{ processors: [...] }`.",
      "type": "object",
      "properties": {
        "calls": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "successes": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "failures": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "timeouts": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "queueTimeouts": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "skippedCircuitOpen": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "skippedOverloaded": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "averageLatencyMs": {
          "type": "number",
          "format": "double"
        },
        "maxLatencyMs": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "lastError": {
          "type": [
            "string",
            "null"
          ]
        },
        "lastSuccessAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        }
      },
      "required": [
        "calls",
        "successes",
        "failures",
        "timeouts",
        "queueTimeouts",
        "skippedCircuitOpen",
        "skippedOverloaded",
        "averageLatencyMs",
        "maxLatencyMs"
      ]
    }
  }
}
```

:::

### processors.test {#rpc-processors-test}

Descripción del contrato:

```text
Runs one processor against a sample event
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ProcessorTestParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "processorId": {
      "type": "string"
    },
    "event": true
  },
  "required": [
    "pluginId",
    "processorId",
    "event"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ProcessorOutcomeDto",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "processorId": {
      "type": "string"
    },
    "ok": {
      "type": "boolean"
    },
    "durationMs": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "result": true,
    "error": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "pluginId",
    "processorId",
    "ok",
    "durationMs",
    "result"
  ]
}
```

:::

### publisher.create {#rpc-publisher-create}

Descripción del contrato:

```text
Requests a Cloud publisher namespace (starts pending admin approval)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherCreateParams",
  "type": "object",
  "properties": {
    "namespace": {
      "type": "string"
    }
  },
  "required": [
    "namespace"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherSummary",
  "description": "A publisher namespace the signed-in account belongs to.",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "namespace": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "role": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "namespace",
    "status",
    "role"
  ]
}
```

:::

### publisher.delete {#rpc-publisher-delete}

Descripción del contrato:

```text
Deletes an owned publisher namespace that has no other members, keys, uploads, releases, transfers or step-up records
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherIdParams",
  "type": "object",
  "properties": {
    "publisherId": {
      "type": "string"
    }
  },
  "required": [
    "publisherId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherDeleteResult",
  "description": "Result of deleting a publisher namespace. `publisher_id` is the resolved\nid, which can differ from the namespace the caller typed.",
  "type": "object",
  "properties": {
    "publisherId": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "publisherId",
    "deleted"
  ]
}
```

:::

### publisher.keys {#rpc-publisher-keys}

Descripción del contrato:

```text
Lists the signing keys of one publisher, pending and approved
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherIdParams",
  "type": "object",
  "properties": {
    "publisherId": {
      "type": "string"
    }
  },
  "required": [
    "publisherId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherKeysResult",
  "type": "object",
  "properties": {
    "keys": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PublisherKeyRecord"
      }
    }
  },
  "required": [
    "keys"
  ],
  "$defs": {
    "PublisherKeyRecord": {
      "description": "A signing-key record as the backend reports it. `status` is `pending`\nuntil an independent Cloud admin approves the key; pending keys sign\nnothing the registry trusts.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "keyId": {
          "type": "string"
        },
        "publicKey": {
          "type": "string"
        },
        "fingerprint": {
          "type": "string"
        },
        "status": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "keyId",
        "publicKey",
        "fingerprint",
        "status"
      ]
    }
  }
}
```

:::

### publisher.keys.enroll {#rpc-publisher-keys-enroll}

Descripción del contrato:

```text
Enrolls a signing key: step-up, challenge, local key generation and registration
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherEnrollParams",
  "type": "object",
  "properties": {
    "publisherId": {
      "type": "string"
    },
    "password": {
      "description": "Backend account password for the session-bound step-up grant. Held in\nprocess memory only for this call; never stored.",
      "type": "string"
    },
    "keyId": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "publisherId",
    "password"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherEnrollResult",
  "type": "object",
  "properties": {
    "record": {
      "$ref": "#/$defs/PublisherKeyRecord"
    },
    "fingerprint": {
      "type": "string"
    },
    "keyFile": {
      "description": "Local private-key file. Never send this file to Cloud.",
      "type": "string"
    }
  },
  "required": [
    "record",
    "fingerprint",
    "keyFile"
  ],
  "$defs": {
    "PublisherKeyRecord": {
      "description": "A signing-key record as the backend reports it. `status` is `pending`\nuntil an independent Cloud admin approves the key; pending keys sign\nnothing the registry trusts.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "keyId": {
          "type": "string"
        },
        "publicKey": {
          "type": "string"
        },
        "fingerprint": {
          "type": "string"
        },
        "status": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "keyId",
        "publicKey",
        "fingerprint",
        "status"
      ]
    }
  }
}
```

:::

### publisher.list {#rpc-publisher-list}

Descripción del contrato:

```text
Lists the Cloud publisher namespaces the signed-in account belongs to
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherListResult",
  "type": "object",
  "properties": {
    "publishers": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PublisherSummary"
      }
    }
  },
  "required": [
    "publishers"
  ],
  "$defs": {
    "PublisherSummary": {
      "description": "A publisher namespace the signed-in account belongs to.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "namespace": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "role": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "namespace",
        "status",
        "role"
      ]
    }
  }
}
```

:::

### publisher.publication.request {#rpc-publisher-publication-request}

Descripción del contrato:

```text
Requests publication review for a release (needs a reviewer role)
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherReleaseParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherPublicationResult",
  "description": "Publication review request as the backend reports it.",
  "type": "object",
  "properties": {
    "jobId": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "processingAvailable": {
      "type": "boolean"
    }
  },
  "required": [
    "jobId",
    "status",
    "processingAvailable"
  ]
}
```

:::

### publisher.releases.get {#rpc-publisher-releases-get}

Descripción del contrato:

```text
Fetches one plugin release for status review
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherReleaseParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherReleaseResult",
  "type": "object",
  "properties": {
    "release": {
      "$ref": "#/$defs/PublisherReleaseView"
    }
  },
  "required": [
    "release"
  ],
  "$defs": {
    "PublisherReleaseView": {
      "description": "A plugin release as reported by Cloud. Unknown backend fields are\nignored so newer servers stay compatible.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "publisherId": {
          "type": "string"
        },
        "uploadId": {
          "type": "string"
        },
        "publisherKeyId": {
          "type": "string"
        },
        "pluginId": {
          "type": "string"
        },
        "version": {
          "type": "string"
        },
        "target": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "yanked": {
          "type": "boolean",
          "default": false
        },
        "yankReason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "id",
        "publisherId",
        "uploadId",
        "publisherKeyId",
        "pluginId",
        "version",
        "target",
        "status"
      ]
    }
  }
}
```

:::

### publisher.releases.submit {#rpc-publisher-releases-submit}

Descripción del contrato:

```text
Submits an uploaded artifact as a plugin release for review
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherSubmitParams",
  "type": "object",
  "properties": {
    "uploadId": {
      "type": "string"
    },
    "publisherKeyId": {
      "type": "string"
    },
    "pluginId": {
      "type": "string"
    },
    "version": {
      "type": "string"
    },
    "target": {
      "type": "string",
      "default": "any"
    }
  },
  "required": [
    "uploadId",
    "publisherKeyId",
    "pluginId",
    "version"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherReleaseResult",
  "type": "object",
  "properties": {
    "release": {
      "$ref": "#/$defs/PublisherReleaseView"
    }
  },
  "required": [
    "release"
  ],
  "$defs": {
    "PublisherReleaseView": {
      "description": "A plugin release as reported by Cloud. Unknown backend fields are\nignored so newer servers stay compatible.",
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "publisherId": {
          "type": "string"
        },
        "uploadId": {
          "type": "string"
        },
        "publisherKeyId": {
          "type": "string"
        },
        "pluginId": {
          "type": "string"
        },
        "version": {
          "type": "string"
        },
        "target": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "yanked": {
          "type": "boolean",
          "default": false
        },
        "yankReason": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "id",
        "publisherId",
        "uploadId",
        "publisherKeyId",
        "pluginId",
        "version",
        "target",
        "status"
      ]
    }
  }
}
```

:::

### publisher.uploads.send {#rpc-publisher-uploads-send}

Descripción del contrato:

```text
Uploads a local plugin artifact to object storage for a publisher
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherUploadParams",
  "type": "object",
  "properties": {
    "publisherId": {
      "type": "string"
    },
    "path": {
      "description": "Local `.plugin` artifact. The host reads and uploads it; the path\nmust exist on the host filesystem.",
      "type": "string"
    }
  },
  "required": [
    "publisherId",
    "path"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PublisherUploadResult",
  "type": "object",
  "properties": {
    "uploadId": {
      "type": "string"
    },
    "status": {
      "type": "string"
    }
  },
  "required": [
    "uploadId",
    "status"
  ]
}
```

:::

### rankings.contribute {#rpc-rankings-contribute}

Descripción del contrato:

```text
Apply an idempotent plugin or custom ranking contribution
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ExternalContribution",
  "description": "One externally reported contribution (plugin or agent). `eventId` is a\ncaller-chosen idempotency key; replays are acknowledged without scoring.",
  "type": "object",
  "properties": {
    "eventId": {
      "type": "string"
    },
    "creatorId": {
      "type": "string"
    },
    "roomId": {
      "type": "string"
    },
    "source": {
      "description": "Namespaced source such as `plugin.event` or `plugin.<id>.<name>`.",
      "type": "string"
    },
    "user": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "label": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "team": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "customKey": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "option": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "metrics": {
      "type": "object",
      "additionalProperties": {
        "type": "integer",
        "format": "uint64",
        "minimum": 0
      }
    }
  },
  "required": [
    "eventId",
    "creatorId",
    "roomId",
    "source",
    "metrics"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ContributionOutcome",
  "type": "object",
  "properties": {
    "duplicate": {
      "type": "boolean"
    }
  },
  "required": [
    "duplicate"
  ]
}
```

:::

### rankings.create {#rpc-rankings-create}

Descripción del contrato:

```text
Create a ranking definition
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Definition",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "id": {
      "type": "string"
    },
    "creatorId": {
      "type": "string"
    },
    "roomId": {
      "type": "string"
    },
    "groupBy": {
      "$ref": "#/$defs/GroupBy",
      "default": "user"
    },
    "window": {
      "$ref": "#/$defs/Window",
      "default": {
        "type": "session"
      }
    },
    "userLimits": {
      "anyOf": [
        {
          "$ref": "#/$defs/UserLimits"
        },
        {
          "type": "null"
        }
      ]
    },
    "sources": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/SourceRule"
      }
    },
    "limit": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "capacity": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    }
  },
  "required": [
    "schemaVersion",
    "id",
    "creatorId",
    "roomId",
    "sources",
    "limit",
    "capacity"
  ],
  "$defs": {
    "GroupBy": {
      "description": "Available grouping keys. Missing keys are rejected, never guessed.",
      "type": "string",
      "enum": [
        "user",
        "gift",
        "event_type",
        "option",
        "team",
        "custom_key"
      ]
    },
    "Window": {
      "description": "Rolling windows retain at most `max_events` accepted scored contributions.\nEntries expire at `accepted_at + duration_ms`, inclusive.",
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "session"
            }
          },
          "required": [
            "type"
          ]
        },
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "rolling"
            },
            "durationMs": {
              "type": "integer",
              "format": "uint64",
              "minimum": 0
            },
            "maxEvents": {
              "type": "integer",
              "format": "uint",
              "minimum": 0
            }
          },
          "required": [
            "type",
            "durationMs",
            "maxEvents"
          ]
        },
        {
          "description": "Accumulates for one calendar day at `utc_offset_minutes` (-840..=840)\nand resets scores, limits and integrity counters at local midnight.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "daily"
            },
            "utcOffsetMinutes": {
              "type": "integer",
              "format": "int32",
              "default": 0
            }
          },
          "required": [
            "type"
          ]
        }
      ]
    },
    "UserLimits": {
      "description": "Limits apply to scored contributions per user until the ranking is reset.",
      "type": "object",
      "properties": {
        "maxContributions": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "cooldownMs": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "maxUsers": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "maxUsers"
      ]
    },
    "SourceRule": {
      "description": "An integer multiplier. Scores are in whole units; no rounding is performed.",
      "type": "object",
      "properties": {
        "source": {
          "type": "string"
        },
        "metric": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "enabled": {
          "type": "boolean"
        },
        "giftMultipliers": {
          "description": "Per-gift integer multiplier, defaulting to 1 when no override exists.\nA value of 0 disables this metric for that gift.",
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint64",
            "minimum": 0
          }
        }
      },
      "required": [
        "source",
        "metric",
        "weight",
        "enabled"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### rankings.delete {#rpc-rankings-delete}

Descripción del contrato:

```text
Delete a ranking
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### rankings.get {#rpc-rankings-get}

Descripción del contrato:

```text
Get a ranking definition
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Definition",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "id": {
      "type": "string"
    },
    "creatorId": {
      "type": "string"
    },
    "roomId": {
      "type": "string"
    },
    "groupBy": {
      "$ref": "#/$defs/GroupBy",
      "default": "user"
    },
    "window": {
      "$ref": "#/$defs/Window",
      "default": {
        "type": "session"
      }
    },
    "userLimits": {
      "anyOf": [
        {
          "$ref": "#/$defs/UserLimits"
        },
        {
          "type": "null"
        }
      ]
    },
    "sources": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/SourceRule"
      }
    },
    "limit": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "capacity": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    }
  },
  "required": [
    "schemaVersion",
    "id",
    "creatorId",
    "roomId",
    "sources",
    "limit",
    "capacity"
  ],
  "$defs": {
    "GroupBy": {
      "description": "Available grouping keys. Missing keys are rejected, never guessed.",
      "type": "string",
      "enum": [
        "user",
        "gift",
        "event_type",
        "option",
        "team",
        "custom_key"
      ]
    },
    "Window": {
      "description": "Rolling windows retain at most `max_events` accepted scored contributions.\nEntries expire at `accepted_at + duration_ms`, inclusive.",
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "session"
            }
          },
          "required": [
            "type"
          ]
        },
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "rolling"
            },
            "durationMs": {
              "type": "integer",
              "format": "uint64",
              "minimum": 0
            },
            "maxEvents": {
              "type": "integer",
              "format": "uint",
              "minimum": 0
            }
          },
          "required": [
            "type",
            "durationMs",
            "maxEvents"
          ]
        },
        {
          "description": "Accumulates for one calendar day at `utc_offset_minutes` (-840..=840)\nand resets scores, limits and integrity counters at local midnight.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "daily"
            },
            "utcOffsetMinutes": {
              "type": "integer",
              "format": "int32",
              "default": 0
            }
          },
          "required": [
            "type"
          ]
        }
      ]
    },
    "UserLimits": {
      "description": "Limits apply to scored contributions per user until the ranking is reset.",
      "type": "object",
      "properties": {
        "maxContributions": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "cooldownMs": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "maxUsers": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "maxUsers"
      ]
    },
    "SourceRule": {
      "description": "An integer multiplier. Scores are in whole units; no rounding is performed.",
      "type": "object",
      "properties": {
        "source": {
          "type": "string"
        },
        "metric": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "enabled": {
          "type": "boolean"
        },
        "giftMultipliers": {
          "description": "Per-gift integer multiplier, defaulting to 1 when no override exists.\nA value of 0 disables this metric for that gift.",
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint64",
            "minimum": 0
          }
        }
      },
      "required": [
        "source",
        "metric",
        "weight",
        "enabled"
      ]
    }
  }
}
```

:::

### rankings.list {#rpc-rankings-list}

Descripción del contrato:

```text
List rankings
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingList",
  "type": "object",
  "properties": {
    "rankings": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Definition"
      }
    }
  },
  "required": [
    "rankings"
  ],
  "$defs": {
    "Definition": {
      "type": "object",
      "properties": {
        "schemaVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "id": {
          "type": "string"
        },
        "creatorId": {
          "type": "string"
        },
        "roomId": {
          "type": "string"
        },
        "groupBy": {
          "$ref": "#/$defs/GroupBy",
          "default": "user"
        },
        "window": {
          "$ref": "#/$defs/Window",
          "default": {
            "type": "session"
          }
        },
        "userLimits": {
          "anyOf": [
            {
              "$ref": "#/$defs/UserLimits"
            },
            {
              "type": "null"
            }
          ]
        },
        "sources": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/SourceRule"
          }
        },
        "limit": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "capacity": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "schemaVersion",
        "id",
        "creatorId",
        "roomId",
        "sources",
        "limit",
        "capacity"
      ]
    },
    "GroupBy": {
      "description": "Available grouping keys. Missing keys are rejected, never guessed.",
      "type": "string",
      "enum": [
        "user",
        "gift",
        "event_type",
        "option",
        "team",
        "custom_key"
      ]
    },
    "Window": {
      "description": "Rolling windows retain at most `max_events` accepted scored contributions.\nEntries expire at `accepted_at + duration_ms`, inclusive.",
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "session"
            }
          },
          "required": [
            "type"
          ]
        },
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "rolling"
            },
            "durationMs": {
              "type": "integer",
              "format": "uint64",
              "minimum": 0
            },
            "maxEvents": {
              "type": "integer",
              "format": "uint",
              "minimum": 0
            }
          },
          "required": [
            "type",
            "durationMs",
            "maxEvents"
          ]
        },
        {
          "description": "Accumulates for one calendar day at `utc_offset_minutes` (-840..=840)\nand resets scores, limits and integrity counters at local midnight.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "daily"
            },
            "utcOffsetMinutes": {
              "type": "integer",
              "format": "int32",
              "default": 0
            }
          },
          "required": [
            "type"
          ]
        }
      ]
    },
    "UserLimits": {
      "description": "Limits apply to scored contributions per user until the ranking is reset.",
      "type": "object",
      "properties": {
        "maxContributions": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "cooldownMs": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "maxUsers": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "maxUsers"
      ]
    },
    "SourceRule": {
      "description": "An integer multiplier. Scores are in whole units; no rounding is performed.",
      "type": "object",
      "properties": {
        "source": {
          "type": "string"
        },
        "metric": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "enabled": {
          "type": "boolean"
        },
        "giftMultipliers": {
          "description": "Per-gift integer multiplier, defaulting to 1 when no override exists.\nA value of 0 disables this metric for that gift.",
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint64",
            "minimum": 0
          }
        }
      },
      "required": [
        "source",
        "metric",
        "weight",
        "enabled"
      ]
    }
  }
}
```

:::

### rankings.metrics {#rpc-rankings-metrics}

Descripción del contrato:

```text
List available native delta metrics
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MetricList",
  "type": "object",
  "properties": {
    "metrics": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/MetricDescriptor"
      }
    }
  },
  "required": [
    "metrics"
  ],
  "$defs": {
    "MetricDescriptor": {
      "type": "object",
      "properties": {
        "source": {
          "type": "string"
        },
        "metric": {
          "type": "string"
        },
        "description": {
          "type": "string"
        },
        "unit": {
          "type": "string"
        }
      },
      "required": [
        "source",
        "metric",
        "description",
        "unit"
      ]
    }
  }
}
```

:::

### rankings.pause {#rpc-rankings-pause}

Descripción del contrato:

```text
Pause a ranking
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### rankings.reset {#rpc-rankings-reset}

Descripción del contrato:

```text
Reset a ranking
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### rankings.resume {#rpc-rankings-resume}

Descripción del contrato:

```text
Resume a ranking
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### rankings.snapshot {#rpc-rankings-snapshot}

Descripción del contrato:

```text
Get a ranking snapshot
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingId",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Snapshot",
  "type": "object",
  "properties": {
    "rankingId": {
      "type": "string"
    },
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "creatorId": {
      "type": "string"
    },
    "roomId": {
      "type": "string"
    },
    "window": {
      "$ref": "#/$defs/Window"
    },
    "revision": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "instanceId": {
      "description": "Opaque identity of this ranking instance, retained by clean checkpoints.",
      "type": [
        "string",
        "null"
      ]
    },
    "integrityStatus": {
      "description": "Accounting completeness cannot be inferred from local state alone.",
      "type": "string"
    },
    "rejected": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "dropped": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "limited": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0,
      "default": 0
    },
    "cooldownRejected": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0,
      "default": 0
    },
    "paused": {
      "type": "boolean"
    },
    "entries": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Entry"
      }
    },
    "totalScore": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "totalParticipants": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    }
  },
  "required": [
    "rankingId",
    "schemaVersion",
    "creatorId",
    "roomId",
    "window",
    "revision",
    "integrityStatus",
    "rejected",
    "dropped",
    "paused",
    "entries",
    "totalScore",
    "totalParticipants"
  ],
  "$defs": {
    "Window": {
      "description": "Rolling windows retain at most `max_events` accepted scored contributions.\nEntries expire at `accepted_at + duration_ms`, inclusive.",
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "session"
            }
          },
          "required": [
            "type"
          ]
        },
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "rolling"
            },
            "durationMs": {
              "type": "integer",
              "format": "uint64",
              "minimum": 0
            },
            "maxEvents": {
              "type": "integer",
              "format": "uint",
              "minimum": 0
            }
          },
          "required": [
            "type",
            "durationMs",
            "maxEvents"
          ]
        },
        {
          "description": "Accumulates for one calendar day at `utc_offset_minutes` (-840..=840)\nand resets scores, limits and integrity counters at local midnight.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "daily"
            },
            "utcOffsetMinutes": {
              "type": "integer",
              "format": "int32",
              "default": 0
            }
          },
          "required": [
            "type"
          ]
        }
      ]
    },
    "Entry": {
      "description": "Optional display data supplied by a source adapter. Identity and scores\nremain the ranking key and integer score, never these presentation fields.",
      "type": "object",
      "properties": {
        "key": {
          "type": "string"
        },
        "rank": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "score": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "label": {
          "type": "string",
          "default": ""
        },
        "userId": {
          "type": [
            "string",
            "null"
          ]
        },
        "uniqueId": {
          "type": [
            "string",
            "null"
          ]
        },
        "nickname": {
          "type": [
            "string",
            "null"
          ]
        },
        "avatarUrl": {
          "type": [
            "string",
            "null"
          ]
        },
        "giftId": {
          "type": [
            "string",
            "null"
          ]
        },
        "iconUrl": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "key",
        "rank",
        "score"
      ]
    }
  }
}
```

:::

### rankings.update {#rpc-rankings-update}

Descripción del contrato:

```text
Update a paused ranking; score changes require reset
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RankingUpdate",
  "type": "object",
  "properties": {
    "definition": {
      "$ref": "#/$defs/Definition"
    },
    "reset": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "definition"
  ],
  "$defs": {
    "Definition": {
      "type": "object",
      "properties": {
        "schemaVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "id": {
          "type": "string"
        },
        "creatorId": {
          "type": "string"
        },
        "roomId": {
          "type": "string"
        },
        "groupBy": {
          "$ref": "#/$defs/GroupBy",
          "default": "user"
        },
        "window": {
          "$ref": "#/$defs/Window",
          "default": {
            "type": "session"
          }
        },
        "userLimits": {
          "anyOf": [
            {
              "$ref": "#/$defs/UserLimits"
            },
            {
              "type": "null"
            }
          ]
        },
        "sources": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/SourceRule"
          }
        },
        "limit": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        },
        "capacity": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "schemaVersion",
        "id",
        "creatorId",
        "roomId",
        "sources",
        "limit",
        "capacity"
      ]
    },
    "GroupBy": {
      "description": "Available grouping keys. Missing keys are rejected, never guessed.",
      "type": "string",
      "enum": [
        "user",
        "gift",
        "event_type",
        "option",
        "team",
        "custom_key"
      ]
    },
    "Window": {
      "description": "Rolling windows retain at most `max_events` accepted scored contributions.\nEntries expire at `accepted_at + duration_ms`, inclusive.",
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "session"
            }
          },
          "required": [
            "type"
          ]
        },
        {
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "rolling"
            },
            "durationMs": {
              "type": "integer",
              "format": "uint64",
              "minimum": 0
            },
            "maxEvents": {
              "type": "integer",
              "format": "uint",
              "minimum": 0
            }
          },
          "required": [
            "type",
            "durationMs",
            "maxEvents"
          ]
        },
        {
          "description": "Accumulates for one calendar day at `utc_offset_minutes` (-840..=840)\nand resets scores, limits and integrity counters at local midnight.",
          "type": "object",
          "properties": {
            "type": {
              "type": "string",
              "const": "daily"
            },
            "utcOffsetMinutes": {
              "type": "integer",
              "format": "int32",
              "default": 0
            }
          },
          "required": [
            "type"
          ]
        }
      ]
    },
    "UserLimits": {
      "description": "Limits apply to scored contributions per user until the ranking is reset.",
      "type": "object",
      "properties": {
        "maxContributions": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "cooldownMs": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0,
          "default": null
        },
        "maxUsers": {
          "type": "integer",
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "maxUsers"
      ]
    },
    "SourceRule": {
      "description": "An integer multiplier. Scores are in whole units; no rounding is performed.",
      "type": "object",
      "properties": {
        "source": {
          "type": "string"
        },
        "metric": {
          "type": "string"
        },
        "weight": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "enabled": {
          "type": "boolean"
        },
        "giftMultipliers": {
          "description": "Per-gift integer multiplier, defaulting to 1 when no override exists.\nA value of 0 disables this metric for that gift.",
          "type": "object",
          "additionalProperties": {
            "type": "integer",
            "format": "uint64",
            "minimum": 0
          }
        }
      },
      "required": [
        "source",
        "metric",
        "weight",
        "enabled"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### registry.cloudCatalog {#rpc-registry-cloud-catalog}

Descripción del contrato:

```text
Discovers plugin metadata from the configured Cloud instance; installation requires separate signature verification
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogQuery",
  "type": "object",
  "properties": {
    "query": {
      "type": "string",
      "default": ""
    },
    "after": {
      "type": [
        "string",
        "null"
      ]
    },
    "generation": {
      "description": "Exact decimal generation; JavaScript numbers cannot represent all i64s.",
      "type": [
        "string",
        "null"
      ]
    },
    "target": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogPage",
  "type": "object",
  "properties": {
    "generation": {
      "type": [
        "string",
        "null"
      ]
    },
    "items": {
      "type": "array",
      "items": true
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "items"
  ]
}
```

:::

### registry.cloudCatalogPaginationCapabilities {#rpc-registry-cloud-catalog-pagination-capabilities}

Descripción del contrato:

```text
Discovers bounded Cloud catalog pagination capabilities
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogPaginationCapabilities",
  "type": "object",
  "properties": {
    "schemaVersion": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "summaryPath": {
      "type": "string"
    },
    "versionPagePath": {
      "type": "string"
    },
    "maxItems": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "maxBytes": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "versionOrder": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "schemaVersion",
    "summaryPath",
    "versionPagePath",
    "maxItems",
    "maxBytes",
    "versionOrder"
  ]
}
```

:::

### registry.cloudCatalogSummaries {#rpc-registry-cloud-catalog-summaries}

Descripción del contrato:

```text
Reads bounded Cloud plugin summaries without granting installation trust
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogSummariesQuery",
  "type": "object",
  "properties": {
    "query": {
      "type": [
        "string",
        "null"
      ]
    },
    "target": {
      "type": [
        "string",
        "null"
      ]
    },
    "generation": {
      "type": [
        "string",
        "null"
      ]
    },
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogSummariesPage",
  "type": "object",
  "properties": {
    "generation": {
      "type": [
        "string",
        "null"
      ]
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CloudCatalogSummary"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "items"
  ],
  "$defs": {
    "CloudCatalogSummary": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "metadataPath": {
          "type": "string"
        },
        "latestStableVersion": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "metadataPath"
      ]
    }
  }
}
```

:::

### registry.cloudCatalogVersions {#rpc-registry-cloud-catalog-versions}

Descripción del contrato:

```text
Reads one bounded Cloud plugin version page
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogVersionsQuery",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "target": {
      "type": [
        "string",
        "null"
      ]
    },
    "generation": {
      "type": [
        "string",
        "null"
      ]
    },
    "cursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CloudCatalogVersionsPage",
  "type": "object",
  "properties": {
    "generation": {
      "type": "string"
    },
    "id": {
      "type": "string"
    },
    "metadataPath": {
      "type": "string"
    },
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CloudCatalogVersion"
      }
    },
    "nextCursor": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "generation",
    "id",
    "metadataPath",
    "items"
  ],
  "$defs": {
    "CloudCatalogVersion": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "target": {
          "type": "string"
        },
        "sha256": {
          "type": "string"
        },
        "size": {
          "type": "string"
        },
        "yanked": {
          "type": "boolean"
        },
        "keyRevoked": {
          "type": "boolean"
        },
        "publisherApproved": {
          "type": "boolean"
        },
        "advisory": {
          "anyOf": [
            {
              "$ref": "#/$defs/CloudCatalogAdvisory"
            },
            {
              "type": "null"
            }
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "version",
        "target",
        "sha256",
        "size",
        "yanked",
        "keyRevoked",
        "publisherApproved"
      ]
    },
    "CloudCatalogAdvisory": {
      "type": "object",
      "properties": {
        "severity": {
          "type": "string"
        },
        "message": {
          "type": [
            "string",
            "null"
          ]
        },
        "url": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "severity"
      ]
    }
  }
}
```

:::

### registry.defaults.get {#rpc-registry-defaults-get}

Descripción del contrato:

```text
Default update channel, auto-update rule, check interval, and sideload policy
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryDefaults",
  "type": "object",
  "properties": {
    "channel": {
      "type": "string",
      "default": "stable"
    },
    "autoUpdate": {
      "$ref": "#/$defs/AutoUpdate",
      "default": "notify"
    },
    "checkIntervalHours": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0,
      "default": 12
    },
    "allowSideload": {
      "type": "boolean",
      "default": true
    }
  },
  "$defs": {
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    }
  }
}
```

:::

### registry.defaults.set {#rpc-registry-defaults-set}

Descripción del contrato:

```text
Updates the default plugin update and sideload policy
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryDefaults",
  "type": "object",
  "properties": {
    "channel": {
      "type": "string",
      "default": "stable"
    },
    "autoUpdate": {
      "$ref": "#/$defs/AutoUpdate",
      "default": "notify"
    },
    "checkIntervalHours": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0,
      "default": 12
    },
    "allowSideload": {
      "type": "boolean",
      "default": true
    }
  },
  "$defs": {
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryDefaults",
  "type": "object",
  "properties": {
    "channel": {
      "type": "string",
      "default": "stable"
    },
    "autoUpdate": {
      "$ref": "#/$defs/AutoUpdate",
      "default": "notify"
    },
    "checkIntervalHours": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0,
      "default": 12
    },
    "allowSideload": {
      "type": "boolean",
      "default": true
    }
  },
  "$defs": {
    "AutoUpdate": {
      "type": "string",
      "enum": [
        "off",
        "notify",
        "patch",
        "minor"
      ]
    }
  }
}
```

:::

### registry.list {#rpc-registry-list}

Descripción del contrato:

```text
Configured plugin registries with verification and refresh state
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryListResult",
  "type": "object",
  "properties": {
    "registries": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/RegistryStatus"
      }
    }
  },
  "required": [
    "registries"
  ],
  "$defs": {
    "RegistryStatus": {
      "type": "object",
      "properties": {
        "name": {
          "type": "string"
        },
        "url": {
          "type": "string"
        },
        "enabled": {
          "type": "boolean"
        },
        "priority": {
          "type": "integer",
          "format": "int32"
        },
        "scopes": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "builtin": {
          "type": "boolean"
        },
        "verified": {
          "type": "boolean"
        },
        "fingerprints": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "description": {
          "type": [
            "string",
            "null"
          ]
        },
        "refreshedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        },
        "error": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "name",
        "url",
        "enabled",
        "priority",
        "scopes",
        "builtin",
        "verified",
        "fingerprints"
      ]
    }
  }
}
```

:::

### registry.package {#rpc-registry-package}

Descripción del contrato:

```text
The verified registry document of one plugin
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryPackageParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "registry": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryPackageView",
  "type": "object",
  "properties": {
    "registry": {
      "type": "string"
    },
    "document": {
      "$ref": "#/$defs/PackageDocument"
    },
    "liveStatuses": {
      "type": "object",
      "additionalProperties": {
        "$ref": "#/$defs/LiveReleaseStatus"
      },
      "default": {}
    }
  },
  "required": [
    "registry",
    "document"
  ],
  "$defs": {
    "PackageDocument": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "description": {
          "type": [
            "string",
            "null"
          ]
        },
        "icon": {
          "type": [
            "string",
            "null"
          ]
        },
        "categories": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "tags": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "homepage": {
          "type": [
            "string",
            "null"
          ]
        },
        "repository": {
          "type": [
            "string",
            "null"
          ]
        },
        "license": {
          "type": [
            "string",
            "null"
          ]
        },
        "screenshots": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "dist-tags": {
          "type": "object",
          "additionalProperties": {
            "type": "string"
          }
        },
        "releases": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Release"
          },
          "default": []
        }
      },
      "required": [
        "id",
        "name"
      ]
    },
    "Release": {
      "type": "object",
      "properties": {
        "version": {
          "type": "string"
        },
        "channel": {
          "type": "string",
          "default": "stable"
        },
        "publishedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0,
          "default": 0
        },
        "yanked": {
          "type": "boolean",
          "default": false
        },
        "advisory": {
          "anyOf": [
            {
              "$ref": "#/$defs/Advisory"
            },
            {
              "type": "null"
            }
          ]
        },
        "runtime": {
          "type": "string"
        },
        "engines": {
          "type": "object",
          "additionalProperties": {
            "type": "string"
          }
        },
        "schemaVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "protocolVersion": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "abiVersion": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint32",
          "minimum": 0
        },
        "permissions": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "capabilities": {
          "type": "array",
          "items": {
            "type": "string"
          },
          "default": []
        },
        "dependencies": {
          "type": "object",
          "additionalProperties": {
            "type": "string"
          }
        },
        "changelog": {
          "type": [
            "string",
            "null"
          ]
        },
        "artifacts": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Artifact"
          }
        }
      },
      "required": [
        "version",
        "runtime",
        "schemaVersion",
        "protocolVersion",
        "artifacts"
      ]
    },
    "Advisory": {
      "type": "object",
      "properties": {
        "severity": {
          "$ref": "#/$defs/AdvisorySeverity"
        },
        "message": {
          "type": "string"
        },
        "url": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "severity",
        "message"
      ]
    },
    "AdvisorySeverity": {
      "type": "string",
      "enum": [
        "low",
        "moderate",
        "high",
        "critical"
      ]
    },
    "Artifact": {
      "type": "object",
      "properties": {
        "target": {
          "type": "string"
        },
        "url": {
          "type": "string"
        },
        "size": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "sha256": {
          "type": "string"
        },
        "keyId": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "target",
        "url",
        "size",
        "sha256"
      ]
    },
    "LiveReleaseStatus": {
      "description": "Current Cloud status of the exact host artifact, separate from the\nimmutable signed snapshot. `Unknown` never authorizes installation.",
      "type": "string",
      "enum": [
        "unknown",
        "approved",
        "yanked",
        "key-revoked",
        "publisher-unapproved",
        "advisory",
        "incompatible"
      ]
    }
  }
}
```

:::

### registry.refresh {#rpc-registry-refresh}

Descripción del contrato:

```text
Re-reads and re-verifies registry keys and configuration
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryRefreshParams",
  "type": "object",
  "properties": {
    "name": {
      "type": [
        "string",
        "null"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RegistryListResult",
  "type": "object",
  "properties": {
    "registries": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/RegistryStatus"
      }
    }
  },
  "required": [
    "registries"
  ],
  "$defs": {
    "RegistryStatus": {
      "type": "object",
      "properties": {
        "name": {
          "type": "string"
        },
        "url": {
          "type": "string"
        },
        "enabled": {
          "type": "boolean"
        },
        "priority": {
          "type": "integer",
          "format": "int32"
        },
        "scopes": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "builtin": {
          "type": "boolean"
        },
        "verified": {
          "type": "boolean"
        },
        "fingerprints": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "description": {
          "type": [
            "string",
            "null"
          ]
        },
        "refreshedAt": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint64",
          "minimum": 0
        },
        "error": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "name",
        "url",
        "enabled",
        "priority",
        "scopes",
        "builtin",
        "verified",
        "fingerprints"
      ]
    }
  }
}
```

:::

### registry.search {#rpc-registry-search}

Descripción del contrato:

```text
Searches enabled registries' catalogs
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SearchQuery",
  "type": "object",
  "properties": {
    "query": {
      "type": "string",
      "default": ""
    },
    "category": {
      "type": [
        "string",
        "null"
      ]
    },
    "registry": {
      "type": [
        "string",
        "null"
      ]
    },
    "page": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0,
      "default": 0
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SearchResults",
  "type": "object",
  "properties": {
    "entries": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/SearchEntry"
      }
    },
    "total": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "page": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "pages": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "errors": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "entries",
    "total",
    "page",
    "pages"
  ],
  "$defs": {
    "SearchEntry": {
      "type": "object",
      "properties": {
        "registry": {
          "type": "string"
        },
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "publisher": {
          "type": [
            "string",
            "null"
          ]
        },
        "description": {
          "type": [
            "string",
            "null"
          ]
        },
        "icon": {
          "type": [
            "string",
            "null"
          ]
        },
        "categories": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "tags": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "latest": {
          "type": "string"
        },
        "runtime": {
          "type": "string"
        },
        "channel": {
          "description": "Release channel of `latest` (`stable` when omitted by older documents).",
          "type": "string",
          "default": "stable"
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0,
          "default": 0
        }
      },
      "required": [
        "registry",
        "id",
        "name",
        "latest",
        "runtime"
      ]
    }
  }
}
```

:::

### rpc.discover {#rpc-rpc-discover}

Descripción del contrato:

```text
Lists every method with descriptions and JSON Schemas
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "DiscoverResult",
  "type": "object",
  "properties": {
    "methods": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/MethodMeta"
      }
    }
  },
  "required": [
    "methods"
  ],
  "$defs": {
    "MethodMeta": {
      "description": "Discoverable method metadata (see `rpc.discover` / `rpc.schema`).",
      "type": "object",
      "properties": {
        "name": {
          "type": "string"
        },
        "description": {
          "type": "string"
        },
        "sideEffect": {
          "type": "boolean"
        },
        "destructive": {
          "description": "Deletes or resets persisted state (agents should confirm first).",
          "type": "boolean",
          "default": false
        },
        "requiresDesktop": {
          "description": "Needs a desktop host (native dialogs); headless hosts refuse it.",
          "type": "boolean",
          "default": false
        },
        "concurrency": {
          "anyOf": [
            {
              "$ref": "#/$defs/ConcurrencyStrategy"
            },
            {
              "type": "null"
            }
          ]
        },
        "durableCommands": {
          "type": "boolean",
          "default": false
        },
        "paramsSchema": true,
        "resultSchema": true
      },
      "required": [
        "name",
        "description",
        "sideEffect",
        "paramsSchema",
        "resultSchema"
      ]
    },
    "ConcurrencyStrategy": {
      "type": "string",
      "enum": [
        "compare-and-set",
        "additive",
        "exclusive-transition"
      ]
    }
  }
}
```

:::

### rpc.schema {#rpc-rpc-schema}

Descripción del contrato:

```text
Returns one method metadata entry with its schemas
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SchemaParams",
  "type": "object",
  "properties": {
    "method": {
      "type": "string"
    }
  },
  "required": [
    "method"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "MethodMeta",
  "description": "Discoverable method metadata (see `rpc.discover` / `rpc.schema`).",
  "type": "object",
  "properties": {
    "name": {
      "type": "string"
    },
    "description": {
      "type": "string"
    },
    "sideEffect": {
      "type": "boolean"
    },
    "destructive": {
      "description": "Deletes or resets persisted state (agents should confirm first).",
      "type": "boolean",
      "default": false
    },
    "requiresDesktop": {
      "description": "Needs a desktop host (native dialogs); headless hosts refuse it.",
      "type": "boolean",
      "default": false
    },
    "concurrency": {
      "anyOf": [
        {
          "$ref": "#/$defs/ConcurrencyStrategy"
        },
        {
          "type": "null"
        }
      ]
    },
    "durableCommands": {
      "type": "boolean",
      "default": false
    },
    "paramsSchema": true,
    "resultSchema": true
  },
  "required": [
    "name",
    "description",
    "sideEffect",
    "paramsSchema",
    "resultSchema"
  ],
  "$defs": {
    "ConcurrencyStrategy": {
      "type": "string",
      "enum": [
        "compare-and-set",
        "additive",
        "exclusive-transition"
      ]
    }
  }
}
```

:::

### sync.disable {#rpc-sync-disable}

Descripción del contrato:

```text
Opts this device out of Cloud plugin-selection sync
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncStatusResult",
  "description": "Everything the UI may show. No tokens, no plugin code, ever.",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "signedIn": {
      "type": "boolean"
    },
    "syncing": {
      "type": "boolean"
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastSyncedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "enabled",
    "signedIn",
    "syncing",
    "pending",
    "conflicts"
  ]
}
```

:::

### sync.enable {#rpc-sync-enable}

Descripción del contrato:

```text
Opts this device into Cloud plugin-selection sync
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncStatusResult",
  "description": "Everything the UI may show. No tokens, no plugin code, ever.",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "signedIn": {
      "type": "boolean"
    },
    "syncing": {
      "type": "boolean"
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastSyncedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "enabled",
    "signedIn",
    "syncing",
    "pending",
    "conflicts"
  ]
}
```

:::

### sync.now {#rpc-sync-now}

Descripción del contrato:

```text
Pulls and pushes plugin selections without automatically applying remote changes
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncNowResult",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "applied": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "skipped": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "applicationDeferred": {
      "description": "At least one remote selection was retained without automatic local\napplication. This is not a count of local differences or failures.",
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "pushed",
    "pulled",
    "applied",
    "skipped",
    "conflicts"
  ]
}
```

:::

### sync.resolve {#rpc-sync-resolve}

Descripción del contrato:

```text
Conflict resolution is unavailable until local recovery is protected
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncResolveParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    },
    "keepLocal": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "key"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncStatusResult",
  "description": "Everything the UI may show. No tokens, no plugin code, ever.",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "signedIn": {
      "type": "boolean"
    },
    "syncing": {
      "type": "boolean"
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastSyncedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "enabled",
    "signedIn",
    "syncing",
    "pending",
    "conflicts"
  ]
}
```

:::

### sync.status {#rpc-sync-status}

Descripción del contrato:

```text
Shows the Cloud sync state without exposing any credentials
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncStatusResult",
  "description": "Everything the UI may show. No tokens, no plugin code, ever.",
  "type": "object",
  "properties": {
    "enabled": {
      "type": "boolean"
    },
    "signedIn": {
      "type": "boolean"
    },
    "syncing": {
      "type": "boolean"
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastSyncedAt": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "enabled",
    "signedIn",
    "syncing",
    "pending",
    "conflicts"
  ]
}
```

:::

### sync.uncertain.list {#rpc-sync-uncertain-list}

Descripción del contrato:

```text
Lists selections with an uncertain upload outcome
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Array_of_string",
  "type": "array",
  "items": {
    "type": "string"
  }
}
```

:::

### sync.uncertain.resolve {#rpc-sync-uncertain-resolve}

Descripción del contrato:

```text
Resolves a reviewed uncertain upload
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncUncertainResolveParams",
  "type": "object",
  "properties": {
    "handle": {
      "type": "string"
    },
    "choice": {
      "$ref": "#/$defs/SyncRecoveryChoice"
    }
  },
  "additionalProperties": false,
  "required": [
    "handle",
    "choice"
  ],
  "$defs": {
    "SyncRecoveryChoice": {
      "type": "string",
      "enum": [
        "keepLocal",
        "takeCloud",
        "takeCloudIncludingNewer"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncRecoveryOutcome",
  "type": "string",
  "enum": [
    "resolved",
    "newerEditNeedsReview"
  ]
}
```

:::

### sync.uncertain.review {#rpc-sync-uncertain-review}

Descripción del contrato:

```text
Reads the current Cloud value for an uncertain upload
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncUncertainReviewParams",
  "type": "object",
  "properties": {
    "key": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "key"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncRecoveryReview",
  "type": "object",
  "properties": {
    "handle": {
      "type": "string"
    },
    "key": {
      "type": "string"
    },
    "base": {
      "$ref": "#/$defs/SyncRecoveryValue"
    },
    "original": {
      "$ref": "#/$defs/SyncRecoveryValue"
    },
    "local": {
      "$ref": "#/$defs/SyncRecoveryValue"
    },
    "cloud": {
      "$ref": "#/$defs/SyncRecoveryValue"
    }
  },
  "required": [
    "handle",
    "key",
    "base",
    "original",
    "local",
    "cloud"
  ],
  "$defs": {
    "SyncRecoveryValue": {
      "description": "A nonsecret projection of a single selection shown during explicit review.",
      "type": "object",
      "properties": {
        "state": {
          "type": "string"
        },
        "version": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        }
      },
      "required": [
        "state"
      ]
    }
  }
}
```

:::

### sync.v2.changes.list {#rpc-sync-v2-changes-list}

Descripción del contrato:

```text
Reads the durable v2 workspace (cached Cloud values and pending edits) without contacting Cloud
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Array_of_V2ChangeEntry",
  "type": "array",
  "items": {
    "$ref": "#/$defs/V2ChangeEntry"
  },
  "$defs": {
    "V2ChangeEntry": {
      "description": "Read-only projection of one durable v2 workspace entry: the last fetched\nCloud record, the pending local edit when there is one, and whether a newer\nlocal decision waits behind it. Nothing here contacts Cloud. Values are\nprojected only for the credential-free `plugin-selections` and\n`preferences` and `variables` collections; every other collection (notably\n`plugin-settings`) is reduced to metadata and never leaves the host.",
      "type": "object",
      "properties": {
        "collection": {
          "type": "string"
        },
        "key": {
          "type": "string"
        },
        "remote": {
          "$ref": "#/$defs/V2ConflictValue"
        },
        "pending": {
          "anyOf": [
            {
              "$ref": "#/$defs/V2PendingChange"
            },
            {
              "type": "null"
            }
          ]
        },
        "hasNewer": {
          "type": "boolean"
        }
      },
      "required": [
        "collection",
        "key",
        "remote",
        "hasNewer"
      ]
    },
    "V2ConflictValue": {
      "description": "A generic nonsecret projection for UI comparison. `revision` is present\nfor Cloud-backed values; `value` carries the portable JSON when present.",
      "type": "object",
      "properties": {
        "state": {
          "type": "string"
        },
        "revision": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        },
        "value": true,
        "version": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        }
      },
      "required": [
        "state"
      ]
    },
    "V2PendingChange": {
      "description": "One pending local edit of a v2 workspace entry, with the frozen Cloud base it\nwas made against. `status` is `queued`, `unconfirmed` or `conflict`.\n\nFor `plugin-settings` entries `base` and `local` carry no value (their\n`value` is always null): settings are arbitrary plugin data that may be\nsensitive, so only `changed_keys`, the sorted top-level setting names whose\nvalue differs from the base (or that were added or removed), is projected.\nIt is `null` for every other collection.",
      "type": "object",
      "properties": {
        "status": {
          "type": "string"
        },
        "base": {
          "$ref": "#/$defs/V2ConflictValue"
        },
        "local": {
          "$ref": "#/$defs/V2ConflictValue"
        },
        "changedKeys": {
          "type": [
            "array",
            "null"
          ],
          "items": {
            "type": "string"
          }
        }
      },
      "required": [
        "status",
        "base",
        "local"
      ]
    }
  }
}
```

:::

### sync.v2.conflict.list {#rpc-sync-v2-conflict-list}

Descripción del contrato:

```text
Lists v2 conflicts for the current account without contacting Cloud
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Array_of_V2ConflictTarget",
  "type": "array",
  "items": {
    "$ref": "#/$defs/V2ConflictTarget"
  },
  "$defs": {
    "V2ConflictTarget": {
      "description": "One v2 conflict key for the current account.",
      "type": "object",
      "properties": {
        "collection": {
          "type": "string"
        },
        "key": {
          "type": "string"
        }
      },
      "required": [
        "collection",
        "key"
      ]
    }
  }
}
```

:::

### sync.v2.conflict.resolve {#rpc-sync-v2-conflict-resolve}

Descripción del contrato:

```text
Resolves a reviewed v2 conflict
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncV2ConflictResolveParams",
  "type": "object",
  "properties": {
    "handle": {
      "type": "string"
    },
    "choice": {
      "$ref": "#/$defs/V2ConflictChoice"
    }
  },
  "additionalProperties": false,
  "required": [
    "handle",
    "choice"
  ],
  "$defs": {
    "V2ConflictChoice": {
      "type": "string",
      "enum": [
        "keepLocal",
        "takeCloud"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "V2ConflictOutcome",
  "type": "string",
  "enum": [
    "resolved"
  ]
}
```

:::

### sync.v2.conflict.review {#rpc-sync-v2-conflict-review}

Descripción del contrato:

```text
Reads the Cloud comparison for one reviewed v2 conflict
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncV2ConflictReviewParams",
  "type": "object",
  "properties": {
    "collection": {
      "type": "string"
    },
    "key": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "collection",
    "key"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "V2ConflictReview",
  "description": "Reviewed v2 conflict comparison bound to a one-time handle. Resolution\nre-reads Cloud and rejects the handle unless the fresh comparison matches.",
  "type": "object",
  "properties": {
    "handle": {
      "type": "string"
    },
    "collection": {
      "type": "string"
    },
    "key": {
      "type": "string"
    },
    "base": {
      "$ref": "#/$defs/V2ConflictValue"
    },
    "local": {
      "$ref": "#/$defs/V2ConflictValue"
    },
    "cloud": {
      "$ref": "#/$defs/V2ConflictValue"
    },
    "hasNewer": {
      "type": "boolean"
    }
  },
  "required": [
    "handle",
    "collection",
    "key",
    "base",
    "local",
    "cloud",
    "hasNewer"
  ],
  "$defs": {
    "V2ConflictValue": {
      "description": "A generic nonsecret projection for UI comparison. `revision` is present\nfor Cloud-backed values; `value` carries the portable JSON when present.",
      "type": "object",
      "properties": {
        "state": {
          "type": "string"
        },
        "revision": {
          "type": [
            "integer",
            "null"
          ],
          "format": "int64"
        },
        "value": true,
        "version": {
          "type": [
            "string",
            "null"
          ]
        },
        "enabled": {
          "type": [
            "boolean",
            "null"
          ]
        }
      },
      "required": [
        "state"
      ]
    }
  }
}
```

:::

### sync.v2.discover {#rpc-sync-v2-discover}

Descripción del contrato:

```text
Checks Cloud v2 compatibility without enabling synchronization
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2Discovery",
  "description": "Compatibility is informational, not permission to write or apply data.",
  "type": "object",
  "properties": {
    "state": {
      "$ref": "#/$defs/WorkspaceV2DiscoveryState"
    },
    "desktopSyncAvailable": {
      "type": "boolean"
    },
    "selected": {
      "description": "True only for the currently signed-in account with a completed v2\nmarker and matching, enabled account-scoped consent.",
      "type": "boolean"
    }
  },
  "required": [
    "state",
    "desktopSyncAvailable",
    "selected"
  ],
  "$defs": {
    "WorkspaceV2DiscoveryState": {
      "type": "string",
      "enum": [
        "syncDisabled",
        "signInRequired",
        "backendNotSupported",
        "backendCompatible"
      ]
    }
  }
}
```

:::

### sync.v2.inventory.repair {#rpc-sync-v2-inventory-repair}

Descripción del contrato:

```text
Archives and clears only reviewed absent local install flags; keeps Cloud queues and plugin data
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceInventoryRepairParams",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "review"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceInventoryReview",
  "description": "Reviewed local-only reconciliation of install flags for absent packages.",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    },
    "plugins": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "review",
    "plugins"
  ]
}
```

:::

### sync.v2.inventory.review {#rpc-sync-v2-inventory-review}

Descripción del contrato:

```text
Reviews absent local packages without changing sync queues
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceInventoryReview",
  "description": "Reviewed local-only reconciliation of install flags for absent packages.",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    },
    "plugins": {
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "review",
    "plugins"
  ]
}
```

:::

### sync.v2.migrate {#rpc-sync-v2-migrate}

Descripción del contrato:

```text
Migrates this account from v1 to v2 and activates the server write-epoch policy
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2Migration",
  "description": "Result of the one-time v1 to v2 migration. `completed` means the local\ncutover committed; `policy_activated` means the server write-epoch policy\nis active for this account. A completed migration with\n`policy_activated` false can be retried by calling migrate again.",
  "type": "object",
  "properties": {
    "selections": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "retainedV1Only": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "completed": {
      "type": "boolean"
    },
    "policyActivated": {
      "type": "boolean"
    }
  },
  "required": [
    "selections",
    "pending",
    "conflicts",
    "retainedV1Only",
    "completed",
    "policyActivated"
  ]
}
```

:::

### sync.v2.now {#rpc-sync-v2-now}

Descripción del contrato:

```text
Synchronize an already selected v2 workspace without applying Cloud records
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2SyncResult",
  "description": "A v2 network pass persists its cache and attempts supported plugin state\nchanges; other Cloud records are not applied by this operation.",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "workspacePending": {
      "description": "Pending edits in the v2 workspace; additional SQLite intents may be\nindicated by `more_queued`.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "availableRecords": {
      "description": "Cached records available for application or review.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "moreQueued": {
      "type": "boolean"
    }
  },
  "required": [
    "pushed",
    "pulled",
    "workspacePending",
    "availableRecords",
    "conflicts",
    "moreQueued"
  ]
}
```

:::

### sync.v2.preview {#rpc-sync-v2-preview}

Descripción del contrato:

```text
Reviews local migration inputs without changing or enabling synchronization
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2Preview",
  "description": "Informational local migration estimate; it is not an authorization token.",
  "type": "object",
  "properties": {
    "selections": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pending": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "retainedV1Only": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "migrationAvailable": {
      "type": "boolean"
    }
  },
  "required": [
    "selections",
    "pending",
    "conflicts",
    "retainedV1Only",
    "migrationAvailable"
  ]
}
```

:::

### sync.v2.rebuild {#rpc-sync-v2-rebuild}

Descripción del contrato:

```text
Rebuilds the fetched Cloud baseline after cursor expiry
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "null",
  "type": "null"
}
```

:::

### sync.v2.section {#rpc-sync-v2-section}

Descripción del contrato:

```text
Publishes only the requested section and returns its application candidates; other downloaded records remain cached
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncSectionParams",
  "type": "object",
  "properties": {
    "section": {
      "$ref": "#/$defs/SyncSection"
    }
  },
  "additionalProperties": false,
  "required": [
    "section"
  ],
  "$defs": {
    "SyncSection": {
      "description": "Sections with native publication and application adapters.",
      "type": "string",
      "enum": [
        "plugins",
        "variables"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2SyncResult",
  "description": "A v2 network pass persists its cache and attempts supported plugin state\nchanges; other Cloud records are not applied by this operation.",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "workspacePending": {
      "description": "Pending edits in the v2 workspace; additional SQLite intents may be\nindicated by `more_queued`.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "availableRecords": {
      "description": "Cached records available for application or review.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "moreQueued": {
      "type": "boolean"
    }
  },
  "required": [
    "pushed",
    "pulled",
    "workspacePending",
    "availableRecords",
    "conflicts",
    "moreQueued"
  ]
}
```

:::

### sync.v2.selected {#rpc-sync-v2-selected}

Descripción del contrato:

```text
Reads the selected Cloud protocol without contacting the server
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "boolean",
  "type": "boolean"
}
```

:::

### sync.v2.stagePluginSettings {#rpc-sync-v2-stage-plugin-settings}

Descripción del contrato:

```text
Stages plugin settings for v2 sync
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncV2StagePluginSettingsParams",
  "type": "object",
  "properties": {
    "pluginId": {
      "type": "string"
    },
    "settings": true
  },
  "additionalProperties": false,
  "required": [
    "pluginId",
    "settings"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "null",
  "type": "null"
}
```

:::

### sync.v2.stagePreferences {#rpc-sync-v2-stage-preferences}

Descripción del contrato:

```text
Stages desktop preferences for v2 sync
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "null",
  "type": "null"
}
```

:::

### sync.v2.stageVariables {#rpc-sync-v2-stage-variables}

Descripción del contrato:

```text
Stages runtime variables for v2 sync; secrets are excluded and never leave the host; needs the Cloud variables collection
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncV2StageVariablesParams",
  "type": "object",
  "properties": {
    "variables": {
      "description": "Variables to create or update in the Cloud workspace.",
      "type": "array",
      "items": {
        "$ref": "#/$defs/VariableInput"
      },
      "default": []
    },
    "remove": {
      "description": "Names whose Cloud record should be deleted (also how a variable that\nbecame secret is withdrawn from the Cloud).",
      "type": "array",
      "items": {
        "type": "string"
      },
      "default": []
    }
  },
  "additionalProperties": false,
  "$defs": {
    "VariableInput": {
      "description": "One local variable offered for sync.",
      "type": "object",
      "properties": {
        "name": {
          "type": "string"
        },
        "type": {
          "$ref": "#/$defs/VariableKind"
        },
        "value": {
          "description": "`text`: string; `number`: finite number; `boolean`; `list`: array of\nstrings. For `secret` the value is ignored and dropped."
        }
      },
      "additionalProperties": false,
      "required": [
        "name",
        "type",
        "value"
      ]
    },
    "VariableKind": {
      "description": "Local variable types. `Secret` exists only so the host can recognise and\nexclude it; it has no portable representation.",
      "type": "string",
      "enum": [
        "text",
        "number",
        "boolean",
        "list",
        "secret"
      ]
    }
  }
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SyncV2StageVariablesResult",
  "type": "object",
  "properties": {
    "staged": {
      "description": "Variables with a pending put now.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "removed": {
      "description": "Names with a pending delete now.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "excludedSecrets": {
      "description": "Names of `secret` variables that were left out. Nothing about them was\nstaged or sent.",
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "rejected": {
      "description": "Names the portable contract refuses (bad name, wrong value type, too\nlarge, or a value that looks like a credential). Never staged.",
      "type": "array",
      "items": {
        "type": "string"
      }
    }
  },
  "required": [
    "staged",
    "removed",
    "excludedSecrets",
    "rejected"
  ]
}
```

:::

### sync.v2.variables.apply {#rpc-sync-v2-variables-apply}

Descripción del contrato:

```text
Apply one exact reviewed cached record; rejects changed local, account or Cloud state
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "VariableSyncApply",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "review"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "null",
  "type": "null"
}
```

:::

### sync.v2.variables.fetch {#rpc-sync-v2-variables-fetch}

Descripción del contrato:

```text
Refresh the account cache without publishing queues or applying records
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2SyncResult",
  "description": "A v2 network pass persists its cache and attempts supported plugin state\nchanges; other Cloud records are not applied by this operation.",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "workspacePending": {
      "description": "Pending edits in the v2 workspace; additional SQLite intents may be\nindicated by `more_queued`.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "availableRecords": {
      "description": "Cached records available for application or review.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "moreQueued": {
      "type": "boolean"
    }
  },
  "required": [
    "pushed",
    "pulled",
    "workspacePending",
    "availableRecords",
    "conflicts",
    "moreQueued"
  ]
}
```

:::

### sync.v2.variables.review {#rpc-sync-v2-variables-review}

Descripción del contrato:

```text
Compare local variables with the current account cache without network or application
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "VariableSyncReview",
  "type": "object",
  "properties": {
    "changes": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/VariableSyncChange"
      }
    }
  },
  "required": [
    "changes"
  ],
  "$defs": {
    "VariableSyncChange": {
      "type": "object",
      "properties": {
        "review": {
          "description": "Native comparison reference, never a value or a credential.",
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "local": {
          "anyOf": [
            {
              "$ref": "#/$defs/RuntimeVariable"
            },
            {
              "type": "null"
            }
          ]
        },
        "cloud": {
          "anyOf": [
            {
              "$ref": "#/$defs/RuntimeVariable"
            },
            {
              "type": "null"
            }
          ]
        },
        "cloudDeleted": {
          "type": "boolean"
        },
        "localSecret": {
          "type": "boolean"
        },
        "blockedLocal": {
          "type": "boolean"
        },
        "pendingStatus": {
          "type": [
            "string",
            "null"
          ]
        },
        "canSend": {
          "type": "boolean"
        },
        "canApply": {
          "type": "boolean"
        },
        "canWithdraw": {
          "type": "boolean"
        }
      },
      "required": [
        "review",
        "name",
        "cloudDeleted",
        "localSecret",
        "blockedLocal",
        "canSend",
        "canApply",
        "canWithdraw"
      ]
    },
    "RuntimeVariable": {
      "description": "`value` retains the existing numeric API. Exact text accompanies integers\noutside JavaScript's safe range so a browser can edit another row without\nrounding an untouched native number. It is never emitted for a secret.",
      "type": "object",
      "properties": {
        "type": {
          "$ref": "#/$defs/RuntimeVariableKind"
        },
        "value": true,
        "numberText": {
          "description": "Required for integers outside JavaScript's exact range. The numeric\n`value` stays for compatibility; this text preserves the native value.",
          "type": [
            "string",
            "null"
          ],
          "maxLength": 4096
        }
      },
      "additionalProperties": false,
      "required": [
        "type",
        "value"
      ]
    },
    "RuntimeVariableKind": {
      "type": "string",
      "enum": [
        "text",
        "number",
        "boolean",
        "list",
        "secret"
      ]
    }
  }
}
```

:::

### sync.v2.variables.send {#rpc-sync-v2-variables-send}

Descripción del contrato:

```text
Publish only the native variable in an exact reviewed comparison
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "VariableSyncApply",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "review"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2SyncResult",
  "description": "A v2 network pass persists its cache and attempts supported plugin state\nchanges; other Cloud records are not applied by this operation.",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "workspacePending": {
      "description": "Pending edits in the v2 workspace; additional SQLite intents may be\nindicated by `more_queued`.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "availableRecords": {
      "description": "Cached records available for application or review.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "moreQueued": {
      "type": "boolean"
    }
  },
  "required": [
    "pushed",
    "pulled",
    "workspacePending",
    "availableRecords",
    "conflicts",
    "moreQueued"
  ]
}
```

:::

### sync.v2.variables.withdraw {#rpc-sync-v2-variables-withdraw}

Descripción del contrato:

```text
Withdraw one reviewed Cloud variable without changing its local value
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "VariableSyncApply",
  "type": "object",
  "properties": {
    "review": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "review"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkspaceV2SyncResult",
  "description": "A v2 network pass persists its cache and attempts supported plugin state\nchanges; other Cloud records are not applied by this operation.",
  "type": "object",
  "properties": {
    "pushed": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "pulled": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "workspacePending": {
      "description": "Pending edits in the v2 workspace; additional SQLite intents may be\nindicated by `more_queued`.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "availableRecords": {
      "description": "Cached records available for application or review.",
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "conflicts": {
      "type": "array",
      "items": {
        "type": "string"
      }
    },
    "moreQueued": {
      "type": "boolean"
    }
  },
  "required": [
    "pushed",
    "pulled",
    "workspacePending",
    "availableRecords",
    "conflicts",
    "moreQueued"
  ]
}
```

:::

### system.doctor {#rpc-system-doctor}

Descripción del contrato:

```text
Structured diagnostics: storage, database, plugins, live, processors
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "DoctorReport",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    },
    "checks": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/DoctorCheck"
      }
    }
  },
  "required": [
    "ok",
    "checks"
  ],
  "$defs": {
    "DoctorCheck": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "message": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "id",
        "status"
      ]
    }
  }
}
```

:::

### system.health {#rpc-system-health}

Descripción del contrato:

```text
Liveness summary: status, live, plugin and processor counts
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### system.info {#rpc-system-info}

Descripción del contrato:

```text
Host info: version, features, paths, pid
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### system.ping {#rpc-system-ping}

Descripción del contrato:

```text
Liveness probe (always { ok: true })
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OkResult",
  "description": "`{ ok: true }` result shared by fire-and-forget mutations.",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### system.requestInputAccess {#rpc-system-request-input-access}

Descripción del contrato:

```text
Probe raw-input access; install the seat rule via one polkit prompt when blocked
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "InputAccessResult",
  "description": "Outcome of [`request_input_access`]: whether capture is usable now,\nplus a human sentence for the UI (success) or the failure detail.",
  "type": "object",
  "properties": {
    "granted": {
      "type": "boolean"
    },
    "message": {
      "type": "string"
    }
  },
  "required": [
    "granted",
    "message"
  ]
}
```

:::

### system.revealFile {#rpc-system-reveal-file}

Descripción del contrato:

```text
Opens the file manager at one file inside the user's Downloads folder
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RevealFileParams",
  "type": "object",
  "properties": {
    "path": {
      "type": "string"
    }
  },
  "required": [
    "path"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RevealFileResult",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### system.saveFile {#rpc-system-save-file}

Descripción del contrato:

```text
Writes one text file into the user's Downloads folder
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SaveFileParams",
  "type": "object",
  "properties": {
    "filename": {
      "type": "string"
    },
    "content": {
      "type": "string"
    }
  },
  "required": [
    "filename",
    "content"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SaveFileResult",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    },
    "path": {
      "type": "string"
    }
  },
  "required": [
    "ok",
    "path"
  ]
}
```

:::

### system.shutdown {#rpc-system-shutdown}

Descripción del contrato:

```text
Stops live, plugin polling, and plugin runtimes
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "ShutdownResult",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    },
    "message": {
      "type": "string"
    }
  },
  "required": [
    "ok",
    "message"
  ]
}
```

:::

### system.snapshot {#rpc-system-snapshot}

Descripción del contrato:

```text
Safe observable state (never includes secrets)
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.accessible.list {#rpc-teams-accessible-list}

Descripción del contrato:

```text
Lists only teams approved for this PC, with owner nicknames instead of email addresses
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PeerMemberships",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/PeerMembership"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "items"
  ],
  "$defs": {
    "PeerMembership": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "ownerNickname": {
          "type": "string",
          "default": ""
        },
        "role": {
          "type": "string"
        },
        "clientKind": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "role",
        "clientKind"
      ]
    }
  }
}
```

:::

### teams.commands.run {#rpc-teams-commands-run}

Descripción del contrato:

```text
Sends one command to a team as this PC's viewer and waits for the host's result
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CommandRunParams",
  "description": "Legacy wire types for Cloud Teams. The in-app transport was removed:\nremote control is owned by the installable `tiktools.remote-control` plugin.",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "operation": {
      "type": "string"
    },
    "args": {
      "default": null
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "operation"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CommandOutcome",
  "type": "object",
  "properties": {
    "commandId": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "code": {
      "type": [
        "string",
        "null"
      ]
    },
    "result": true
  },
  "required": [
    "commandId",
    "status"
  ]
}
```

:::

### teams.devices.enroll {#rpc-teams-devices-enroll}

Descripción del contrato:

```text
Enrolls this PC's device key as a controller or as a team host, after a signed challenge
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamEnrollParams",
  "type": "object",
  "properties": {
    "kind": {
      "description": "`controller` for this PC as a viewer, or `host` for this PC as a served team host.",
      "type": "string"
    },
    "label": {
      "type": "string"
    },
    "hostId": {
      "description": "Required for `host`; the team must belong to the signed-in account.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "kind",
    "label"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamDevice",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "label": {
      "type": "string"
    },
    "kind": {
      "type": "string"
    },
    "hostId": {
      "type": [
        "string",
        "null"
      ]
    },
    "status": {
      "type": "string"
    },
    "isThisDevice": {
      "description": "Set only by the local core after matching this PC's persisted host binding.",
      "type": "boolean",
      "default": false
    },
    "createdAt": {
      "description": "Absent from the enrollment reply; present in the list.",
      "type": "string",
      "default": ""
    }
  },
  "required": [
    "id",
    "label",
    "kind",
    "status"
  ]
}
```

:::

### teams.devices.list {#rpc-teams-devices-list}

Descripción del contrato:

```text
Lists the devices enrolled for the signed-in account
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamDeviceList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamDevice"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamDevice": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "label": {
          "type": "string"
        },
        "kind": {
          "type": "string"
        },
        "hostId": {
          "type": [
            "string",
            "null"
          ]
        },
        "status": {
          "type": "string"
        },
        "isThisDevice": {
          "description": "Set only by the local core after matching this PC's persisted host binding.",
          "type": "boolean",
          "default": false
        },
        "createdAt": {
          "description": "Absent from the enrollment reply; present in the list.",
          "type": "string",
          "default": ""
        }
      },
      "required": [
        "id",
        "label",
        "kind",
        "status"
      ]
    }
  }
}
```

:::

### teams.devices.revoke {#rpc-teams-devices-revoke}

Descripción del contrato:

```text
Revokes an enrolled device and everything it authorizes
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamDeviceParams",
  "type": "object",
  "properties": {
    "deviceId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "deviceId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.grants.list {#rpc-teams-grants-list}

Descripción del contrato:

```text
Lists grants of an owned team
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamGrantList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamGrant"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamGrant": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "deviceId": {
          "type": "string"
        },
        "deviceLabel": {
          "type": "string"
        },
        "role": {
          "type": "string"
        },
        "policy": true,
        "status": {
          "type": "string"
        },
        "revision": {
          "type": "integer",
          "format": "int64"
        }
      },
      "required": [
        "id",
        "deviceId",
        "deviceLabel",
        "role",
        "policy",
        "status",
        "revision"
      ]
    }
  }
}
```

:::

### teams.grants.revoke {#rpc-teams-grants-revoke}

Descripción del contrato:

```text
Revokes a grant and closes its sessions
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamGrantRevokeParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "grantId": {
      "type": "string"
    },
    "expectedRevision": {
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "grantId",
    "expectedRevision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.grants.update {#rpc-teams-grants-update}

Descripción del contrato:

```text
Changes a grant's role or policy; the host must confirm the new revision
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamGrantUpdateParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "grantId": {
      "type": "string"
    },
    "role": {
      "type": [
        "string",
        "null"
      ]
    },
    "policy": true,
    "expectedRevision": {
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "grantId",
    "expectedRevision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.host.start {#rpc-teams-host-start}

Descripción del contrato:

```text
Starts this PC's outbound link for the team it serves; the team must be enrolled first
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RemoteHostStatus",
  "type": "object",
  "properties": {
    "state": {
      "type": "string"
    },
    "hostId": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state"
  ]
}
```

:::

### teams.host.status {#rpc-teams-host-status}

Descripción del contrato:

```text
Status of this PC's outbound link as a team host
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RemoteHostStatus",
  "type": "object",
  "properties": {
    "state": {
      "type": "string"
    },
    "hostId": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state"
  ]
}
```

:::

### teams.host.stop {#rpc-teams-host-stop}

Descripción del contrato:

```text
Stops this PC's outbound link; pending commands become unknown on the relay
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "RemoteHostStatus",
  "type": "object",
  "properties": {
    "state": {
      "type": "string"
    },
    "hostId": {
      "type": [
        "string",
        "null"
      ]
    },
    "lastError": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state"
  ]
}
```

:::

### teams.hosts.create {#rpc-teams-hosts-create}

Descripción del contrato:

```text
Creates a remote-control team owned by the signed-in account
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamCreateParams",
  "type": "object",
  "properties": {
    "name": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "name"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHost",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "protocolVersion": {
      "type": "integer",
      "format": "int32"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "online": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "id",
    "name",
    "status",
    "protocolVersion",
    "revision"
  ]
}
```

:::

### teams.hosts.get {#rpc-teams-hosts-get}

Descripción del contrato:

```text
Reads one owned team
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHost",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "protocolVersion": {
      "type": "integer",
      "format": "int32"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "online": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "id",
    "name",
    "status",
    "protocolVersion",
    "revision"
  ]
}
```

:::

### teams.hosts.list {#rpc-teams-hosts-list}

Descripción del contrato:

```text
Lists the remote-control teams owned by the signed-in account
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamHost"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamHost": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "protocolVersion": {
          "type": "integer",
          "format": "int32"
        },
        "revision": {
          "type": "integer",
          "format": "int64"
        },
        "online": {
          "type": "boolean",
          "default": false
        }
      },
      "required": [
        "id",
        "name",
        "status",
        "protocolVersion",
        "revision"
      ]
    }
  }
}
```

:::

### teams.hosts.update {#rpc-teams-hosts-update}

Descripción del contrato:

```text
Renames, enables or disables an owned team; requires the current revision
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamUpdateParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "name": {
      "type": [
        "string",
        "null"
      ]
    },
    "status": {
      "type": [
        "string",
        "null"
      ]
    },
    "expectedRevision": {
      "type": "integer",
      "format": "int64"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "expectedRevision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHost",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "name": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "protocolVersion": {
      "type": "integer",
      "format": "int32"
    },
    "revision": {
      "type": "integer",
      "format": "int64"
    },
    "online": {
      "type": "boolean",
      "default": false
    }
  },
  "required": [
    "id",
    "name",
    "status",
    "protocolVersion",
    "revision"
  ]
}
```

:::

### teams.invitations.create {#rpc-teams-invitations-create}

Descripción del contrato:

```text
Creates a single-use invitation; the token is returned once and not stored by the host
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamInvitationCreateParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "requestedRole": {
      "type": "string"
    },
    "ttlSeconds": {
      "type": [
        "integer",
        "null"
      ],
      "format": "int64"
    },
    "recipientId": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "requestedRole"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamInvitationCreated",
  "description": "The only reply that carries an invitation token. The owner shares it once.",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "requestedRole": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "expiresAt": {
      "type": "string"
    },
    "token": {
      "type": "string"
    }
  },
  "required": [
    "id",
    "requestedRole",
    "status",
    "expiresAt",
    "token"
  ]
}
```

:::

### teams.invitations.list {#rpc-teams-invitations-list}

Descripción del contrato:

```text
Lists invitations of an owned team; tokens are never listed
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamInvitationList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamInvitation"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamInvitation": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "requestedRole": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "expiresAt": {
          "type": "string"
        },
        "redeemedAt": {
          "type": [
            "string",
            "null"
          ]
        }
      },
      "required": [
        "id",
        "requestedRole",
        "status",
        "expiresAt"
      ]
    }
  }
}
```

:::

### teams.invitations.redeem {#rpc-teams-invitations-redeem}

Descripción del contrato:

```text
Redeems an invitation token with this PC's viewer device; the owner still approves the request
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamRedeemParams",
  "type": "object",
  "properties": {
    "token": {
      "description": "The invitation token shown once by the owner.",
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "token"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamRedeemResult",
  "type": "object",
  "properties": {
    "requestId": {
      "type": "string"
    },
    "hostId": {
      "type": "string"
    },
    "status": {
      "type": "string"
    },
    "requestedRole": {
      "type": "string"
    }
  },
  "required": [
    "requestId",
    "hostId",
    "status",
    "requestedRole"
  ]
}
```

:::

### teams.invitations.revoke {#rpc-teams-invitations-revoke}

Descripción del contrato:

```text
Revokes an unspent invitation
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamInvitationParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "invitationId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "invitationId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.people.search {#rpc-teams-people-search}

Descripción del contrato:

```text
Finds invitation recipients by nickname without returning email addresses
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamPeopleSearchParams",
  "type": "object",
  "properties": {
    "query": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "query"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamPeople",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamPerson"
      }
    }
  },
  "additionalProperties": false,
  "required": [
    "items"
  ],
  "$defs": {
    "TeamPerson": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "nickname": {
          "type": "string"
        },
        "ambiguous": {
          "type": "boolean"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "nickname",
        "ambiguous"
      ]
    }
  }
}
```

:::

### teams.requests.decide {#rpc-teams-requests-decide}

Descripción del contrato:

```text
Approves or denies a join request; approval creates a grant awaiting host confirmation
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamDecisionParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "requestId": {
      "type": "string"
    },
    "decision": {
      "description": "`approve` or `deny`.",
      "type": "string"
    },
    "role": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "requestId",
    "decision"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### teams.requests.list {#rpc-teams-requests-list}

Descripción del contrato:

```text
Lists join requests of an owned team
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamRequestList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamRequest"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamRequest": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "requestedRole": {
          "type": "string"
        },
        "status": {
          "type": "string"
        },
        "deviceLabel": {
          "type": "string"
        },
        "createdAt": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "requestedRole",
        "status",
        "deviceLabel",
        "createdAt"
      ]
    }
  }
}
```

:::

### teams.sessions.list {#rpc-teams-sessions-list}

Descripción del contrato:

```text
Lists open controller sessions of an owned team
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamHostParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamSessionList",
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/TeamSession"
      }
    }
  },
  "required": [
    "items"
  ],
  "$defs": {
    "TeamSession": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "grantId": {
          "type": "string"
        },
        "deviceId": {
          "type": "string"
        },
        "grantRevision": {
          "type": "integer",
          "format": "int64"
        },
        "openedAt": {
          "type": "string"
        }
      },
      "required": [
        "id",
        "grantId",
        "deviceId",
        "grantRevision",
        "openedAt"
      ]
    }
  }
}
```

:::

### teams.sessions.revoke {#rpc-teams-sessions-revoke}

Descripción del contrato:

```text
Closes one controller session
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "TeamSessionParams",
  "type": "object",
  "properties": {
    "hostId": {
      "type": "string"
    },
    "sessionId": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "hostId",
    "sessionId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### ui.feed.backfill {#rpc-ui-feed-backfill}

Descripción del contrato:

```text
Bounded read-only LIVE render history
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "FeedBackfillParams",
  "type": "object",
  "properties": {
    "version": {
      "type": "integer",
      "format": "uint32",
      "minimum": 0
    },
    "after": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0,
      "default": null
    }
  },
  "required": [
    "version",
    "after"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "FeedBackfill",
  "description": "Bounded feed replay payload, matching the existing desktop recovery contract.",
  "type": "object",
  "properties": {
    "oldestCursor": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "latestCursor": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    },
    "depth": {
      "type": "integer",
      "format": "uint",
      "minimum": 0
    },
    "gap": {
      "type": "boolean"
    },
    "truncated": {
      "type": "boolean"
    },
    "events": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/FeedEntry"
      }
    }
  },
  "required": [
    "oldestCursor",
    "latestCursor",
    "depth",
    "gap",
    "truncated",
    "events"
  ],
  "$defs": {
    "FeedEntry": {
      "type": "object",
      "properties": {
        "cursor": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        },
        "event": true
      },
      "required": [
        "cursor",
        "event"
      ]
    }
  }
}
```

:::

### ui.feed.browser {#rpc-ui-feed-browser}

Descripción del contrato:

```text
Bounded browser-safe LIVE history
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "BrowserFeedParams",
  "type": "object",
  "properties": {
    "after": {
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "after"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### ui.feed.creator {#rpc-ui-feed-creator}

Descripción del contrato:

```text
Creator-scoped bounded LIVE history
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorFeedParams",
  "type": "object",
  "properties": {
    "creatorId": {
      "type": "string"
    },
    "streamId": {
      "type": [
        "string",
        "null"
      ]
    },
    "after": {
      "type": "string"
    },
    "limit": {
      "type": [
        "integer",
        "null"
      ],
      "format": "uint",
      "minimum": 0
    }
  },
  "additionalProperties": false,
  "required": [
    "creatorId",
    "after"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "CreatorFeedPage",
  "description": "A creator-local projection. Neither cursors nor the stream identity reveal\nthe sequence or volume of other creators' activity.",
  "type": "object",
  "properties": {
    "creatorId": {
      "type": "string"
    },
    "streamId": {
      "type": [
        "string",
        "null"
      ]
    },
    "oldestCursor": {
      "type": "string"
    },
    "latestCursor": {
      "type": "string"
    },
    "nextCursor": {
      "type": "string"
    },
    "gap": {
      "type": "boolean"
    },
    "truncated": {
      "type": "boolean"
    },
    "events": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/CreatorFeedEvent"
      }
    }
  },
  "required": [
    "creatorId",
    "oldestCursor",
    "latestCursor",
    "nextCursor",
    "gap",
    "truncated",
    "events"
  ],
  "$defs": {
    "CreatorFeedEvent": {
      "type": "object",
      "properties": {
        "cursor": {
          "type": "string"
        },
        "kind": {
          "type": "string"
        },
        "author": {
          "type": "string"
        },
        "authorLookupId": {
          "type": [
            "string",
            "null"
          ]
        },
        "nickname": {
          "type": [
            "string",
            "null"
          ]
        },
        "text": {
          "type": "string"
        }
      },
      "required": [
        "cursor",
        "kind",
        "author",
        "text"
      ]
    }
  }
}
```

:::

### widgets.copyDocumentUrl {#rpc-widgets-copy-document-url}

Descripción del contrato:

```text
Copies the OBS Browser Source URL of a local widget document to the OS clipboard; the URL is never returned
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsCopyResult",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### widgets.documentsCreate {#rpc-widgets-documents-create}

Descripción del contrato:

```text
Creates a local widget document from the built-in starter template of a kind
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentCreateParams",
  "type": "object",
  "properties": {
    "kind": {
      "type": "string"
    },
    "rankingId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "kind"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetDocument",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "title": {
      "type": "string"
    },
    "behavior": true,
    "template": {
      "type": "string"
    },
    "css": {
      "description": "Compiled utility CSS from the last successful save (empty when the\ntemplate does not compile or the stylesheet exceeds the stored cap).\nThe editor preview renders with it; OBS always loads the artifact file.",
      "type": "string",
      "default": ""
    },
    "updatedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "title",
    "behavior",
    "template",
    "updatedAt"
  ]
}
```

:::

### widgets.documentsDelete {#rpc-widgets-documents-delete}

Descripción del contrato:

```text
Deletes one local widget document and its compiled artifacts
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsCopyResult",
  "type": "object",
  "properties": {
    "ok": {
      "type": "boolean"
    }
  },
  "required": [
    "ok"
  ]
}
```

:::

### widgets.documentsEnsure {#rpc-widgets-documents-ensure}

Descripción del contrato:

```text
Finds (or creates) the ranking/reveal document for a ranking id
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentEnsureParams",
  "type": "object",
  "properties": {
    "kind": {
      "type": "string"
    },
    "rankingId": {
      "type": "string"
    },
    "competitionId": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    }
  },
  "required": [
    "kind",
    "rankingId"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetDocument",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "title": {
      "type": "string"
    },
    "behavior": true,
    "template": {
      "type": "string"
    },
    "css": {
      "description": "Compiled utility CSS from the last successful save (empty when the\ntemplate does not compile or the stylesheet exceeds the stored cap).\nThe editor preview renders with it; OBS always loads the artifact file.",
      "type": "string",
      "default": ""
    },
    "updatedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "title",
    "behavior",
    "template",
    "updatedAt"
  ]
}
```

:::

### widgets.documentsGet {#rpc-widgets-documents-get}

Descripción del contrato:

```text
One local widget document by id
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetDocument",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "title": {
      "type": "string"
    },
    "behavior": true,
    "template": {
      "type": "string"
    },
    "css": {
      "description": "Compiled utility CSS from the last successful save (empty when the\ntemplate does not compile or the stylesheet exceeds the stored cap).\nThe editor preview renders with it; OBS always loads the artifact file.",
      "type": "string",
      "default": ""
    },
    "updatedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "title",
    "behavior",
    "template",
    "updatedAt"
  ]
}
```

:::

### widgets.documentsList {#rpc-widgets-documents-list}

Descripción del contrato:

```text
Local widget documents (template + behavior), seeding built-in defaults on first use
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Array_of_WidgetDocumentSummary",
  "type": "array",
  "items": {
    "$ref": "#/$defs/WidgetDocumentSummary"
  },
  "$defs": {
    "WidgetDocumentSummary": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "title": {
          "type": "string"
        },
        "behaviorType": {
          "type": "string"
        },
        "hasScript": {
          "description": "True when the template carries a `<script setup>` block: the\ndocument opted into scripted mode. It backs up to the owner's\nprivate Cloud library like any other document (labeled\n`hasScript` everywhere) and previews through the gateway page\ninstead of in-page.",
          "type": "boolean"
        },
        "updatedAt": {
          "type": "integer",
          "format": "uint64",
          "minimum": 0
        }
      },
      "required": [
        "id",
        "title",
        "behaviorType",
        "hasScript",
        "updatedAt"
      ]
    }
  }
}
```

:::

### widgets.documentsSave {#rpc-widgets-documents-save}

Descripción del contrato:

```text
Saves a local widget document: validates the template (vize) and compiles utility CSS
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":true,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsDocumentSaveParams",
  "type": "object",
  "properties": {
    "id": {
      "type": [
        "string",
        "null"
      ],
      "default": null
    },
    "title": {
      "type": "string"
    },
    "behavior": true,
    "template": {
      "type": "string"
    }
  },
  "required": [
    "title",
    "behavior",
    "template"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetDocumentSaveResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "diagnostics": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/WidgetDiagnostic"
      }
    },
    "css": {
      "type": "string"
    },
    "updatedAt": {
      "type": "integer",
      "format": "uint64",
      "minimum": 0
    }
  },
  "required": [
    "id",
    "diagnostics",
    "css",
    "updatedAt"
  ],
  "$defs": {
    "WidgetDiagnostic": {
      "type": "object",
      "properties": {
        "message": {
          "type": "string"
        },
        "line": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint",
          "minimum": 0
        },
        "column": {
          "type": [
            "integer",
            "null"
          ],
          "format": "uint",
          "minimum": 0
        }
      },
      "required": [
        "message"
      ]
    }
  }
}
```

:::

### widgets.status {#rpc-widgets-status}

Descripción del contrato:

```text
OBS widgets readiness: gateway state, loopback port, and a secret-free hint
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WidgetsStatusResult",
  "type": "object",
  "properties": {
    "state": {
      "$ref": "#/$defs/WidgetsState"
    },
    "port": {
      "type": "integer",
      "format": "uint16",
      "minimum": 0,
      "maximum": 65535
    },
    "error": {
      "description": "Human-safe detail; never contains secrets.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "state",
    "port"
  ],
  "$defs": {
    "WidgetsState": {
      "oneOf": [
        {
          "description": "The Event Gateway plugin is not installed/discovered.",
          "type": "string",
          "const": "missing"
        },
        {
          "description": "Installed but disabled (or unavailable).",
          "type": "string",
          "const": "disabled"
        },
        {
          "description": "Enabled but its process is not running.",
          "type": "string",
          "const": "stopped"
        },
        {
          "description": "Process running, loopback port not accepting yet (mid-startup).",
          "type": "string",
          "const": "starting"
        },
        {
          "description": "Running (or ready to run) but no usable widget credential is stored.",
          "type": "string",
          "const": "credential-unavailable"
        },
        {
          "description": "Gateway answers but `/widgets/*` is not served (assets missing).",
          "type": "string",
          "const": "assets-missing"
        },
        {
          "description": "Reachable socket but no valid gateway HTTP answers.",
          "type": "string",
          "const": "unreachable"
        },
        {
          "description": "Credential present, health OK, every widget bundle served.",
          "type": "string",
          "const": "ready"
        }
      ]
    }
  }
}
```

:::

### workflows.delete {#rpc-workflows-delete}

Descripción del contrato:

```text
Deletes a graph workflow
```

`{"sideEffect":true,"destructive":true,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowDeleteResult",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    },
    "deleted": {
      "type": "boolean"
    }
  },
  "required": [
    "id",
    "deleted"
  ]
}
```

:::

### workflows.disable {#rpc-workflows-disable}

Descripción del contrato:

```text
Disables a graph workflow
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### workflows.enable {#rpc-workflows-enable}

Descripción del contrato:

```text
Enables a graph workflow
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### workflows.get {#rpc-workflows-get}

Descripción del contrato:

```text
One graph workflow by id
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowIdParams",
  "type": "object",
  "properties": {
    "id": {
      "type": "string"
    }
  },
  "required": [
    "id"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::

### workflows.list {#rpc-workflows-list}

Descripción del contrato:

```text
Graph workflows for the node-canvas editor
```

`{"sideEffect":false,"destructive":false,"requiresDesktop":false,"concurrency":null,"durableCommands":false}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Empty",
  "description": "Empty `{}` params shared by read-only methods.",
  "type": "object"
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowListResult",
  "type": "object",
  "properties": {
    "workflows": {
      "type": "array",
      "items": true
    }
  },
  "required": [
    "workflows"
  ]
}
```

:::

### workflows.save {#rpc-workflows-save}

Descripción del contrato:

```text
Creates or replaces a graph workflow
```

`{"sideEffect":true,"destructive":false,"requiresDesktop":false,"concurrency":"compare-and-set","durableCommands":true}`

::: details Parámetros

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "WorkflowSaveParams",
  "type": "object",
  "properties": {
    "graph": true
  },
  "required": [
    "graph"
  ]
}
```

:::

::: details Resultado

```json contract-schema
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AnyValue"
}
```

:::
