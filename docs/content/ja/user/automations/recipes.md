---
title: "実用的な自動化レシピを応用する"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: "ja"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
translationRevision: "fcd4a32c9a0aa2bb2d2f59a7f82721a8acee99acb879f073d5210e9aa2fcae47"
order: 30
---

# 実用的な自動化レシピを応用する {#adapt-practical-automation-recipes}

## 目的と前提条件 {#goal-and-prerequisites}

正常に動く[ログ記録ルール](first-rule.md) を、条件を絞った反応へ発展させます。アクティブなプロファイルと、実際に確認したイベントのフィールドが必要です。まず `core.log` を使い、一致条件と頻度を確認してから別の処理に置き換えます。

## チャットコマンドをマッチさせる {#match-a-chat-command}

ホストはボット形式のコマンドを自動で解析します。コメントが `!` `/` `-` `.` `$` `>` `?` のいずれかで始まり、直後に単語が続く場合、`live.chat` イベントには3つの追加フィールドが載ります: `event.data.command`（プレフィックスを除いた単語、小文字化済み）、`event.data.args`（単語の後のすべて、トリム済み）、`event.data.prefix`（視聴者が使った文字）。通常のチャットにはこれらがなく、ホストがコメント自体から導出するため、ルール側でプレフィックスを剥がしたり大文字小文字を気にしたりする必要はありません。 トリガー選択では汎用の `live.*` 系を表示します: これらのルールは同種の TikTok イベントをすでに受け取り、プラットフォーム固有の `tiktok.*` トリガーとそれで保存済みのルールは従来通り動きます。

`event.data.command` が `hello` に等しい（`eq`）`live.chat` イベントを作成します — プレフィックスなし、小文字で。ログ:

```text
こんにちは {{ event.user.uniqueId }}
```

視聴者は `!hello`、`/hello`、`-hello` をどの大文字小文字でも入力でき、コマンド語が実際の判定基準なのでルールはすべてにマッチします。`30` 秒のユーザーごとのクールダウンを使い、ある視聴者の連発を抑えつつ、別の視聴者には独立した機会を残します。

引数付きコマンドには、第2条件として `event.data.args` が空値に等しくない（`neq`）を追加し、引数なしの裸のコマンドが発火しないようにします。引数はアクションテンプレートで <code v-pre>{{ event.data.args }}</code> として読めます — 楽曲リクエストのルールは、そのまま検索アクションへ渡せ、プレフィックス除去の設定が一切要りません。`event.data.comment` を starts-with でフィルタする古いルールは、これまで通り動き続けます。

モデレーター限定またはサブスクライバー限定のリアクションでも同じフィールドルールを使い、`event.user.isModerator` または `event.user.isSubscriber` に `is-true` を指定します。プラットフォームがそのロールを報告しない場合はどちらのフィールドも `null` または存在しないことがあるため、確認したイベントに明示的な `false` があるのでない限り、`is-false` を「モデレーターではない」「サブスクライバーではない」ための確実な条件として使わないでください。

## 比較演算子を選ぶ {#choose-a-comparison-operator}

どの演算子も、パスにあるイベント値を1つの値または値のリストと比較します。

| 演算子 | 比較 | 文字 |
| --- | --- | --- |
| `eq` | 完全一致; 両辺が数値なら数値比較 | 大文字小文字を区別 |
| `neq` | 否定の一致; リストでは「どれでもない」 | 大文字小文字を区別 |
| `in` | 前後の空白を無視して値全体がリストの1つに一致 | 区別しない |
| `contains` | 値のどこかに含まれる部分文字列 | 区別しない |
| `starts-with` | 値のプレフィックス | 区別しない |
| `not-starts-with` | プレフィックスがない; リストでは全プレフィックスが不在 | 区別しない |
| `gt` `gte` `lt` `lte` | 数値比較; プレーンテキストには決してマッチしない | — |
| `is-true` `is-false` | 真偽状態; 比較値を取らない | — |

コマンドレシピの空テキストのコツはこの表に依存します: 空値への `neq` はフィールドに実際のテキストがある場合だけ通ります。不在または空のフィールドは空値と等しく比較されるからです。

## 条件を満たすギフトを記録する {#record-a-qualifying-gift}

`tiktok.gift` イベントを作り、`event.data.diamondCount` が `10` 以上 (`gte`) の条件を設定します。ログは次のとおりです。

```text
{{ event.user.uniqueId }} からのギフト: {{ event.data.giftName }}
```

最初に実際のギフト詳細を確認します。ダイヤモンドの価値、連続回数、完了フラグは別々のフィールドです。完了時だけ反応させるなら、受信ペイロードに `event.data.repeatEnd` があることを確認し、真偽値 true の条件を使います。名前のフィルターだけで、コンボ完了ごとに1回実行されるとは判断できません。

## 共有する反応の頻度を制限する {#bound-a-shared-reaction}

`tiktok.follow` イベントに全体のクールダウン `10` 秒を設定し、短いログアクションを関連付けます。その間に2人がフォローすると、後の反応が抑制されることがあります。視聴者ごとに機会が必要ならユーザー別の範囲を使います。

複数のアクションでは一覧を順に並べ、全手順が必要なら全アクション実行モードを維持します。ランダムモードは1つを選ぶ方式で、全手順をランダム順に実行する方式ではありません。後続手順を待たせる場合だけ `core.delay` を追加します。

## 期待される結果と提供状況 {#expected-result-and-status}

これらのトリガー、フィールドフィルター、クールダウンはローカルエンジンで利用できます。有効状態とクールダウンの制約の下で、受け付けた一致イベントに対応する実行結果が得られます。プロバイダー固有の動作は実際の LIVE で確認する必要があります。

## 問題が起きたとき {#recovery}

失敗したらログ1つに戻し、ペイロードを確認して一時的に条件を簡単にします。調査中も混雑した配信の制限を解除しないでください。音声、ポイント、HTTP、プラグインのテストでは実際の処理が動きます。追加前に[音声設定](../plugins/audio.md)、[変数](variables.md)、[実行時の診断](../preferences/troubleshooting.md) を確認します。

実際の設定に触れる前にインタラクティブに試せます:

<DemoFrame scenario="automation" locale="ja" panel="automation" title="自動化ワークスペースを試す" />

<TourFrame id="automationEventChat" locale="ja" title="インタラクティブガイド: チャットイベントとコマンド" />

<TourFrame id="automationEventGift" locale="ja" title="インタラクティブガイド: ギフトイベント" />

<TourFrame id="automationEventSocial" locale="ja" title="インタラクティブガイド: ソーシャルイベント" />

<TourFrame id="automationEventRoom" locale="ja" title="インタラクティブガイド: ルームイベント" />

<TourFrame id="automationActionHttp" locale="ja" title="インタラクティブガイド: Webhookアクション (HTTP)" />

<TourFrame id="automationActionVars" locale="ja" title="インタラクティブガイド: アクション内の変数" />
