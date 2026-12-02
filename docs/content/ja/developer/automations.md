---
title: "自動化の実行とスクリプトの契約"
docId: "developer.automations"
translationKey: "developer.automations"
locale: "ja"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "5bbce43490f7cdd13b15c8828bdf6cae9b26bc2e4cac737d20a835f8970a0b26"
translationRevision: "25391ebfdc673e60b16603a6b0974bc7acfad3004d6fded1e29285ab63cf05e8"
order: 150
---

# 自動化の実行とスクリプトの契約 {#automation-execution-and-script-contracts}

## 目的と前提条件 {#goal-and-prerequisites}

ホストの記述子と生成イベント契約を使って自動化を実装します。非公開プロファイルで作業し、意図してテストするまで外部処理を無効にします。[イベント正規化](events.md) と[制御メタデータ](control-api.md) を理解してください。Vue エディターは Rust が所有する実行を設定します。

## 最小のルールを作る {#build-a-minimal-rule}

振る舞いアクションは設定済みアクション種別を保存し、振る舞いイベントはトリガー、フィルター、クールダウン、アクション ID を選びます。ワークフローグラフはバージョン付きノードとポートを構成します。組み込み記述子はコア、プラグイン記述子はインストール済みマニフェストから取得します。別のアクションカタログをエディターに固定しないでください。

1. `src/automation/contracts/generated/event-registry.generated.ts` から実際に送出するトリガーを選びます。
2. サンプルを見て `event.user.uniqueId` や `event.data.giftName` など実在するドット区切りフィールドを選びます。
3. ログか無効なアクションから始め、無害化したイベントでフィルターとクールダウンを試します。
4. 担当のネイティブコーディネーターを通して保存し、必要に応じて編集候補と確認済みバージョンを保持します。

```sh
bun scripts/task.ts contracts
bun scripts/task.ts contracts --check
bun scripts/task.ts test bun automation
```

## CLI での検証 {#cli-verification}

ローカルホストが稼働中なら、CLI は IPC で接続します。エージェントは LIVE チャットに触れずにルールを検証できます。

```sh
target/debug/tiktools automation list --kind event
target/debug/tiktools automation get <id>
target/debug/tiktools automation context --event-type tiktok.chat
```

ドライランはフィルターを評価し、各アクションの動作を報告しますが、実行はしません。レスポンスには `eventSource`（`live`、`sample`、`custom`）、`eventData`（実際に使われたペイロード）、`pinned`（フィルターからサンプルへコピーされた値）が含まれます。

フィルターは `crates/tiktools-core/src/services/automation/filters.rs` の契約であり、テスト用に `src/automation/behavior/filter-simulation.ts` へミラーされ、`tests/fixtures/automation-filters/filter-corpus.json` でケースごとに固定されます。各値演算子は `values: string[]` と `quantifier`（既定 `any`、`all`。`neq` リストは `all` = «none of» に正規化）および任意の `as` エイリアスを受け取ります。一致レコードの勝ち候補は、アクション描画へ <code v-pre>{{ match.&lt;alias&gt; }}</code> / <code v-pre>{{ match.&lt;index&gt; }}</code> として公開されます。値は bounded・sanitized で、クールダウン確保後に注入され、明示的な `match.*` 描画フィールド許可リストを超えた委譲投影へは入りません。レコードは `anyOf` も持てます。これは最大 4 個の平坦なグループ（各最大 12 フィルター）で、グループ同士は OR、`filters` 全体とは AND になります。キャプチャを提供するのは最初に勝ったグループだけです。

```sh
target/debug/tiktools --json automation test --id <id>
target/debug/tiktools --json automation test --id <id> --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}'
```

実際の発火はイベントをライブパイプラインへ配信し、**アクションを実行します**。操作者が求めた場合のみ使用し、先にドライランで確認してください。

```sh
target/debug/tiktools --json automation fire --trigger tiktok.chat --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}'
target/debug/tiktools --json automation fire --trigger tiktok.chat --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}' --record '<editor draft json>'
```

`api call automation.fire '<params>' --dry-run` は発火せずにパラメーターを検証します。`api discover` と `api schema <method>` で現在の契約を確認できます。

## スクリプトの境界 {#script-boundary}

`core.code` とワークフローのスクリプトノードは制限付き QuickJS で動きます。JSON の `event`、`inputs`、および inputs の別名 `data` を受け取ります。Node ローダー、ファイルシステム、ネットワーク、WebView、DB オブジェクトはありません。変換は決定的かつ JSON 直列化可能にし、HTTP、ポイント、音声、プラグイン処理は設定済みホストアクションを使います。ソース・結果の上限と実行予算はブラウザーのタイムアウトではなくホストが管理します。

## 期待される結果と提供状況 {#expected-result-and-status}

保存したルールはコアランタイムと機能ブローカー経由で実行されます。プロセッサーは生フィールドを置換せず `event.intel` に証拠を加えられます。自動化の変更はローカル確認用で、アカウント全体の設定同期ではありません。確認付き変数はネイティブ実装済みです。オーバーレイの変更は別の未マージ作業です。

## 問題が起きたとき {#recovery}

競合では候補を失わず現行レコードと比較します。リモート下書きは所有者確認と権限移譲まで無効のままです。プレビューやマニフェスト確認だけで実行許可は得られません。外部処理の結果不明時は、保持した処理の調査・復旧フローを使います。UI 履歴の再表示で自動化を再実行してはいけません。管理された取り込みは[テンプレート](templates.md)、境界ごとの証拠は[テスト](testing.md) を参照します。

## 運用の詳細 {#operational-details}

以下のグラフはカタログ v1 の trigger → transform → log ポートを使い、無効です。`docs-graph.json` として保存し `automation.nodes.list` で版・ポートを確認します。`workflow save --record` が保存し、`workflow get` とメタデータ付き有効・無効操作で保存状態を確認します。直前の読み取り版を使います。保存・有効化だけでは全 build の完全なグラフ実行器・視覚エディターを証明しません。この checkout の通常 runtime は behavior Events/Actions を実行します。無害な実行確認は[テンプレート](templates.md#operational-details)のログ規則を確認して両レコードを意図的に有効にし、匿名化 chat を試します。グラフ保存は LIVE 実行の証明ではありません。

処理器は `events.enrich` を持つ TextIntel を導入・有効化し、Processors の状態・指標とサンプルを確認します。証拠プロセッサーが先に実行され、`events.decide` を持つ `stage: "decision"` プロセッサーがその後順番に実行されて型付き判定を提案できます。競合解決と適用はホストが担います。`event.intel.comment.spam.score` などの証拠を確認し、組み込みの `core.decision` 制御アクションでルールを作ります。エディターでは通常の設定可能なアクションです。判定を選び、ターゲットのチェックボックスを選択して保存します（未選択はすべてのターゲットを意味します）。エディターは正規の配列ターゲットを書き込み、runtime と下書き検証はレガシーのカンマ区切り文字列も受け入れる共通パーサーを使います。`live.event` は生の受入ストリームのままです。判定後の証拠が必要な consumer は `live.enriched-event` を使います。フィールド不在は false の証拠ではありません。回路開放・飽和では処理器を省略します。サンプル試験は LIVE 全体の受入試験ではありません。

所有者処理が不明なら `automation.library.get`・`automation.definition.get`・`automation.adoption.get`・`automation.approval.get` を使い分けます。pending.commandId・host・候補を保持し、`*.resolve` で元操作を解決します。unknown の場合は現状態を調べてから元 ID と明示了承で `*.review_unknown` を使います。引き継ぎは権限・依存の再レビューが必要で、inspect・preview だけでは不足します。`automation.effects.get {effectId}` は保持済み外部効果を調べるだけで送出を許可せず、盲目的な再試行も提供しません。不明結果を残して運用者が照合します。

```json
{"schemaVersion":1,"id":"docs-example","name":"Docs","enabled":false,"nodes":[{"id":"start","type":"trigger.event","version":1,"position":{"x":0,"y":0},"config":{"eventType":"tiktok.chat"}},{"id":"text","type":"transform.template","version":1,"position":{"x":200,"y":0},"config":{"template":"docs-example"}},{"id":"log","type":"action.log","version":1,"position":{"x":400,"y":0},"config":{"message":"docs-example"}}],"edges":[{"id":"a","kind":"flow","source":"start","sourcePort":"flow","target":"text","targetPort":"flow"},{"id":"b","kind":"flow","source":"text","sourcePort":"flow","target":"log","targetPort":"flow"}]}
```

```sh
tiktools api call automation.nodes.list '{}' --json
tiktools workflow save --record "$(cat docs-graph.json)"
tiktools api call workflows.get '{"id":"docs-example"}' --include-meta --json
tiktools api call workflows.enable '{"id":"docs-example"}' --expected-revision REVISION --dry-run --json
tiktools api call automation.library.get '{}' --json
tiktools api call automation.adoption.get '{}' --json
```
