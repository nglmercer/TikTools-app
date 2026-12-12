---
title: "プラグイン開発の概要"
docId: "developer.plugins.index"
translationKey: "developer.plugins.index"
locale: "ja"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "8a0f1fe705edfbb100b8dffe895c5f43eb293b9fccafe21493ac7026f247b696"
translationRevision: "157d99b4533c4b24108b2dacf17cd8ddf8c71cdd21dbe82af8324ee1bcab5036"
order: 240
---

# プラグイン開発の概要 {#plugin-development-overview}

## 目的と前提条件 {#goal-and-prerequisites}

目的の連携を実現する最小のプラグイン境界を選びます。TikTools は組み込み、ユーザー、開発用ルートから実行パッケージを検出します。パッケージ追加のため特定プラグインをホストへ再コンパイルする必要はありません。対応する devkit/SDK と非公開の開発プロファイルで実処理を試します。

## 作成の流れ {#follow-the-authoring-path}

1. [クイックスタート](quickstart.md) で分離パッケージのひな型を作り、検証・ビルドします。
2. 拡張子だけでなく、ネイティブ依存と信頼に基づき[ランタイム](runtimes.md) を選びます。
3. ホストが処理を確認し設定を描画できるよう[権限と UI](permissions-ui.md) を宣言します。
4. 完全性、発行者の信頼、更新方針には[パッケージとレジストリ](packaging-registry.md) を使います。

低水準の Rust の正本は [`tiktools-plugin-api`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-api) で、マニフェスト検証、プロトコル、UI 契約を持ちます。[`tiktools-plugin-sdk`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-sdk) は Rust 作成 API、`@tiktools/plugin-sdk` は TypeScript ヘルパーと[エディタースキーマ](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-sdk/plugin.schema.json) を提供します。読み込みはフロントエンドではなく `crates/tiktools-plugin-loader` が担当します。

## 提供できる機能 {#understand-contributions}

アクションは型付き結果を通して副作用を要求します。イベントソースはトリガーを公開し、オブザーバーは安定した `{topic,data}` ドメイン包みを上限付きで受信します。プロセッサーは期限、決定的な結合、健全性の分離の下で、副作用のない証拠を `event.intel` に追加します。宣言的な設定・アクションはホストが通常の設定画面を描画できます。独自のコンパイル済みページは専用フレーム・ウィンドウ内の制限付きブローカーを使い、スクリプトはメイン Vue ランタイムに入りません。

マニフェストのテンプレートは、実行可能な効果ではなく、すぐに使えるルールドキュメントを提供します。ホストはそれらを検証して名前空間化し、プラグインがインストール済み・有効・利用可能な間だけ自動化テンプレートギャラリーに公開します。無効化またはアンインストールすると次のスナップショットから除外されます。ギャラリーの文言がインターフェイスのロケールに従うように、テンプレートのタイトル、説明、パラメーターテキストにも同じローカライズ済みテキスト契約を使用してください。

```sh
bun scripts/task.ts test bun packages
bun scripts/task.ts rust test -p tiktools-plugin-api --locked
```

これはホスト・SDK の対象検査で、任意の外部パッケージを検証するものではありません。

## 期待される結果と提供状況 {#expected-result-and-status}

native、process、declarative、QuickJS ベースの `napi-vm` は実装済みです。WASM は任意の枠で、通常ビルドに汎用エンジンはありません。連携例は別の [plugins-example-tiktools リポジトリ](https://github.com/nglmercer/plugins-example-tiktools) にあります。旧文書のソース名だけで同梱製品機能とは判断できません。

## 問題が起きたとき {#recovery}

検出失敗ではマニフェスト互換性、ルート優先順位、対象、入口パスを確認します。要求が拒否されたらホストを迂回せず宣言済み・付与済み機能を確認します。結果不明の起動は置換前に照合します。native/process は OS レベルの信頼制限を持ち、ランタイム名だけではサンドボックスになりません。
