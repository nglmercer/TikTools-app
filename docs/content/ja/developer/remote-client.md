---
title: "リモートクライアントと復旧"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: "ja"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "bf7ec29cb7f2d62e4f376ffa5ed22c815258937b6ccd34a4804a491803078f41"
translationRevision: "afe04220f618a2422aa6166b09f4f26068c7c7b33acf7479d7924ba6ca760ce4"
order: 90
---

# リモートクライアントと復旧 {#remote-clients-and-recovery}

## 目的と前提条件 {#goal-and-prerequisites}

ローカルの LIVE コアを作らずに、別のデバイスからホストを操作します。リモート制御はホストにも CLI にもコンパイルされていません。インストール可能な `tiktools.remote-control` プラグインが WSS リレーを所有し、能力で制限された `host.call` チャネルだけでホストに到達します。ホストでの Cloud サインイン、インストールして有効化したプラグイン、所有者が承認したチーム招待が必要です（権限は[コラボレーション](collaboration.md)、その他の経路は[トランスポート](transports.md)を参照）。

以前の `tiktools remote inspect|pair` コマンド、`--remote-profile` と `--fingerprint` オプション、プロファイルファイル、SDK の `remote-profiles` 機能、`RecoveryStream` ヘルパーはもうありません。`tiktools-desktop --controller` と `--remote-profile` は起動時に拒否され、プラグインを案内するメッセージが表示されます。

## プラグインのゲートウェイを開始する {#start-the-plugin-gateway}

参照実装は [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote) です。パッケージ化されたプラグインではなく例であり、製品版パッケージは外部プラグインリポジトリでビルドされます。マニフェストは 4 つのアクションを提供し、プラグインをインストールして起動すれば CLI から実行できます。

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` はホストチャネルを確認し、`start` はペアリング済みのホストとデバイスのリレーを開き、`stop` は閉じ、`status` は `running` か `stopped` を返します。同じ操作がプラグインの **Remote Control** ページのボタンにもあります。`HOST_ID` と `DEVICE_ID` は、ホストとコントローラーを登録した後に表示される識別子に置き換えます。

## サンプルの認証方法 {#how-the-example-authenticates}

プラグインはベアラートークン、`ControlApi` ハンドル、Cookie、生の設定を受け取りません。`host.call` を通じてホストに 2 つを要求します。

1. `cloud.status` は秘密でない Cloud のオリジンを返します。
2. `remote.controller.ticket` は、ホストが自身の Cloud セッションで発行する短命で 1 回限りのリレーチケットを返します。

これで `/api/v3/remote/socket` を開き、チケットを送り、`controller` ロールの `ready` フレームを待ち、受理した各 `command` フレームを `remote.command.dispatch` に転送します。有効期限、ポリシーのリビジョン、身元はホストが管理するため、プラグインはコントローラーの認可を偽造できません。ディスパッチされるのは閉じた読み取り操作の一覧（LIVE の状態、ワークフロー・オートメーション・コンペティションの読み取り、ポイント情報とリーダーボード）だけで、それ以外は拒否されます。ペアリングと権限は `remote.pair.list`、`remote.grant.list`、`remote.grant.revoke` で管理します。リレー接続はトランスポートを証明するだけで、RPC の権限にはなりません。

## コマンドの同一性を保つ {#preserve-command-identity}

対応する変更の前にメタデータ付きでリソースを読みます。基準リビジョン、ホストインスタンス、永続コマンド ID を保持します。送信後に切断したら元の ID で `collaboration.commands.get` を照会します。受領記録は過去の情報なので現行リソースは別途更新します。ワークフロー無効化・削除、ポイント調整、無効な作成者所有の自動化下書きは契約と権限が異なります。

## 期待される結果と提供状況 {#expected-result-and-status}

リモート制御は実験的です。リレーの開始、ペアリングの完了、リンクの準備完了のいずれも、任意の編集を許可しません。プラグインは呼び出しごとに新しく、範囲が狭く、時間制限のあるセッションを受け取ります。オートメーションのリモート読み取りは閉じた要約だけを公開し、編集可能なソースは公開しません。リモートでの有効化・発火と、ローカル所有者による採用は別の操作です。このビルドのデスクトップには、コントローラーウィンドウもプロファイルに紐づくジャーナルもありません。

## 問題が起きたとき {#recover}

シーケンスに欠落があれば、ネゴシエートした購読のスナップショット／再開の経路を使い、身元が変わったら非公開の投影を消去します。再接続後に業務上の変更を自動で再実行してはいけません。リレーのソケットが閉じると、プラグインは理由を記録し、`stop` を実行するまでランタイムを保持します。`stop` のあとに `start` をもう一度実行すると、新しいチケットが要求されます。複数 PC での実環境での受け入れは、ループバックのテストとは別に報告します。

## 運用の詳細 {#operational-details}

信頼イベントは対応するスナップショット・投影へ適用してから `acknowledge` します。先に確認すると回復証拠を失います。再開にはホストインスタンス・購読・セッション・grant の一致が必要です。gap、文脈変更、カーソル拒否、gap によるブラウザー切断では新しい認可済みスナップショットと購読を取得します。履歴から更新処理を再実行しません。不明な書き込みは[メタデータと元 ID の手順](control-api.md#operational-details)で確認します。

ローカル `event` は `{topic,data?}` で単位型では data がない場合もあります。リモート `event.params` は文字列 sequence、イベント ID、リソース版、actor を持つ ReliableEvent です。`event.gap` は別メソッドです。以下は形式例で、失われた副作用の永続 replay ではありません。

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## コマンドライン操作 {#command-line-operations}

このガイドのすべての操作はCLIからも利用できます——オフライン、スクリプト可能、エージェント対応。使用法の行はパーサー構文であり、すべての言語で英語のままです。

<!--@include: ../../../.generated/cli-domain-web.ja.md-->

規約、JSON出力、破壊的操作のマーカーについては[完全なコマンドリファレンス](cli.md)を参照してください。
