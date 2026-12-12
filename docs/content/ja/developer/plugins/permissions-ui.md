---
title: "プラグインの権限と分離 UI"
docId: "developer.plugins.permissions-ui"
translationKey: "developer.plugins.permissions-ui"
locale: "ja"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "23053eca12109a6827e3483d3025ee8fba955eb548f9c04b654a30699999e918"
translationRevision: "539b40ef7d64cf9ec3cd3f4b75062fe5fcadf27f1888a2c3712d20a7be287c52"
order: 270
---

# プラグインの権限と分離 UI {#plugin-permissions-and-isolated-ui}

## 目的と前提条件 {#goal-and-prerequisites}

プラグインスクリプトをメインアプリへ取り込まず、設定と意図したホスト処理を公開します。検証済みマニフェスト、対応 SDK/UI パッケージ、非公開テストホストを使います。[ランタイムの信頼](runtimes.md) を読んでください。マニフェストの機能はネイティブライブラリや process 実行ファイル用の OS サンドボックスではありません。

## 提供範囲を絞って宣言する {#declare-a-narrow-contribution}

アクションのフィールドと設定は JSON スキーマと UI ヒントで記述します。単純な宣言ページは信頼済みのホスト部品を描画します。イベント要求には `events.publish`、ホスト音声には追加で `audio.play` 機能と `audio.output` 権限が必要です。網羅的な権限一覧を文書に複製せず、正規の[マニフェストスキーマ](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-sdk/plugin.schema.json) と Rust パーサーを確認します。

宣言ページは `recipes.css` を同梱できます。インストーラーは同じユーティリティパイプラインでその規則をコンパイルし、すべてのセレクターをページ部分木にスコープします。ノードはデータなので `class` 属性はありません。ノードに安定した `key` を付け、レンダリング後の `[data-plugin-node="key"]` ハンドルを対象にして、`@apply` でユーティリティを組み立てます。このスタイルシートは特権を持つホスト文書へ入るため、外部リソースの読み込みと、`@keyframes`、`@font-face`、`@property`、`@layer` のような文書グローバルな CSS は実行されず拒否されます。

プロセッサーは宣言済みの情報付加機能を必要とし、副作用のない注釈・表示・ログを返します。ドメインオブザーバーは `events.subscribe` が必要です。上限付き配信で安定した包みを受け取り、Rust 内部列挙型や任意の通信ハンドルは受け取りません。

## 分離した独自ページを作る {#build-an-isolated-custom-page}

`apiVersion:1`、`mode:"webview"` のマニフェスト `ui` は `ui/` 以下の閉じた HTML エントリーを参照します。`webview-ui` テンプレートはインストール時にコンパイルされる Vue 単一ファイルコンポーネントを使い、JavaScript ビルド手順は不要です。メインアプリは不透明オリジンのスクリプト有効フレームを保持し、任意の別ウィンドウは制限付きネイティブブローカーを使います。独自スクリプトはメイン Vue 内で実行しません。

単一ファイルコンポーネントは `ui/` 内の相対 `.js` / `.ts` ヘルパーをインポートできます。インストーラーは到達可能なヘルパーを `__tiktools/sfc/` にミラーし、同じコンパイラーで TypeScript の型を取り除き、静的インポート、再エクスポート、動的インポートを書き換えます。拡張子なしファイルと `index` モジュールも解決され、`.js` を明示した指定子は `.js` がない場合に兄弟 `.ts` を指せます。ベアパッケージインポートとして解決されるのは、承認済みのファーストパーティーモジュール `@tiktools/plugin-ui`、`/tour`、`/icons`、`/kit`、`/guides`、`/jsx-runtime` だけです。TypeScript JSX/TSX のレンダーコードはインストール時に Vue runtime 呼び出しへ変換されます。その他のパッケージインポート、アセットインポート、クエリ/フラグメント接尾辞、`ui/` の外側のファイルは no-build 契約の対象外です。それらを参照するコンポーネントは壊れたページとしてキャッシュされず、インストール警告付きでスキップされます。

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
window.addEventListener('pagehide', stop, { once: true });
```

ホストがプラグイン ID を渡し、クライアントは他の ID を選べません。ブローカーは自身の設定、アクション、候補、イベント、言語・テーマに限定されます。ブローカーなしで開いたページは明示的に失敗します。ページからのアクションは、ボタンが test と表示されても実処理です。

## 期待される結果と提供状況 {#expected-result-and-status}

宣言描画、埋め込みフレーム、ネイティブ別ウィンドウには契約とテストがあります。CORS/CSP、送信元ウィンドウの結び付け、ネイティブの許可リストが共同で境界を守り、Shadow DOM では守れません。WebKitGTK の変更不能 IPC プロパティは、ハンドラー自体が制限されているので削除不要です。

## 復旧と検証 {#recover-and-verify}

空白フレームでは方針を緩める前にアセットパス、CSP、不透明オリジンの CORS を確認します。`broker unavailable` ならホストされている文脈を確認します。`bun scripts/task.ts test bun plugin-ui` と `bun scripts/task.ts test web plugin-webview-host` を実行します。[ブローカーパッケージ](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-ui/src/broker.ts) が包み・バージョンと終了時処理の正本です。

## 運用の詳細 {#operational-details}

証拠プロセッサーには `processorTypes` と `events.enrich` の両方が必要です。判定プロセッサーは `stage: "decision"` と `events.decide` 能力を使います。宣言型は処理コードを実行しないため除外します。パッケージを導入・有効化し、準備状態を確認してからイベントサンプルを試します。TextIntel の manifest と SDK `Plugin::enrich` を参考にし、宣言だけの manifest は使いません。[処理手順](../automations.md#operational-details)も参照してください。

Promise を返す呼び出しは broker 不在で失敗しますが、トップページの `subscribe` は空の解除関数を返し、iframe の購読エラーも無視します。`broker.transport()` と `getSettings()` 等を確認し、拒否エラーを表示します。購読だけは接続確認になりません。以下の正確なコマンドで分離を検証します。

```sh
bun scripts/task.ts test web plugin-webview-host
```

```ts
const broker = createBrokerClient();
console.log(broker.transport());
await broker.getSettings();
```

```json
{"capabilities":["events.enrich"],"processorTypes":[{"id":"acme.analyze","title":{"default":"Analyze"},"eventTypes":["tiktok.chat"],"stage":"evidence","timeoutMs":250,"failureMode":"pass-through","inputs":[{"path":"event.data.comment","role":"message"}]}]}
```
