---
title: "最初のプラグインを作る"
docId: "developer.plugins.quickstart"
translationKey: "developer.plugins.quickstart"
locale: "ja"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "c2456e22c31e6ec81b004f023a76febaa052c09b30aa8d75de3af867dfa59a44"
translationRevision: "769d77390748679475e29a0d0115a1aac2b22ff401456f9ed93895c670459c4f"
order: 250
---

# 最初のプラグインを作る {#build-a-first-plugin}

## 目的と前提条件 {#goal-and-prerequisites}

無害なアクション要約を返す検証済みパッケージを作ります。リポジトリに対応する `tiktools-plugin` devkit と、TypeScript 用 Bun 1.4.4 を使います。例は別の開発ディレクトリに作成します。作成方法の例であり、アプリの依存関係変更ではありません。

## ひな型を作り検証する {#scaffold-and-validate}

TikTools のチェックアウトでタスクランナーから作成用 CLI をビルドします。

```sh
bun scripts/task.ts rust build -p tiktools-plugin-devkit --locked
```

出力の `target/debug/tiktools-plugin` をツールパスへ追加し、選んだ作成ディレクトリで次を実行します。

```sh
tiktools-plugin new acme.hello --template napi-vm-ts --dir acme-hello
cd acme-hello
tiktools-plugin validate
tiktools-plugin validate --publish
```

ひな型には schema-v3 マニフェスト、安定した発行者接頭辞付き ID、アクション記述子、SDK インポート、ビルド設定が含まれます。`napi-vm`、`apiVersion:1`、ビルド済み入口を揃えます。名前は歴史的なもので、現在の実行は QuickJS です。

ユーザー向けのアクションを公開する前に、足場が生成した表示テキストを `{ "default": "...", "i18key": "<plugin>.<action>.<field>" }` オブジェクトに置き換え、パッケージが対応する各ロケールについてマニフェストの `translations` に対応するエントリーを追加します。アクション id、フィールドキー、オプション値、テンプレート構文は翻訳せず、ラベル、説明、ヒント、オプションラベルだけを翻訳してください。

## ゲストを記述しビルドする {#write-and-build-the-guest}

生成アクションは型付き結果の境界内だけで完結できます。

```ts
import { actionConfig, actionResult, definePlugin } from '@tiktools/plugin-sdk';

export default definePlugin({
  call(request) {
    if (request.type !== 'action') return {};
    return actionResult(String(actionConfig(request).message ?? 'こんにちは'));
  },
});
```

その別パッケージで宣言済み依存を導入して `tiktools-plugin build --release` を実行します。JavaScript を事前コンパイルしてアーカイブにします。実行時 TypeScript 変換や Node プロセスはありません。[TypeScript SDK](https://github.com/nglmercer/TikTools-app/blob/remake/packages/plugin-sdk/src/plugin.ts) がヘルパーのシグネチャを所有します。マニフェストスキーマは編集補助で、ホストパーサーが最終的な正本です。

## 期待される結果と提供状況 {#expected-result-and-status}

`validate` は互換性と公開上の問題を報告します。成功したビルドはマニフェスト、入口、完全性情報を含む `.plugin` を作ります。要約だけのアクションに追加ホスト処理は不要です。イベント送出、HTTP、音声を追加する場合は、宣言を更新して要求権限を確認してから試します。

## 復旧と検証 {#recovery-and-verification}

入口がなければ梱包前にビルドし、マニフェストからの相対パスを確認します。process ランタイムに未コンパイル JavaScript を指定しません。ローカル配置は `tiktools-plugin dev stage --into /absolute/path/dev-plugins` と、そのルートを設定した非公開ホストを使います。開発配置とインストールは別で、署名レジストリの信頼は確認できません。配布前に[ランタイム制限](runtimes.md) と[署名](packaging-registry.md) に進みます。

## 運用の詳細 {#operational-details}

`validate` 出力の `hostCompatibility`・`publishReady`・`warnings` を読みます。未ビルドの入口は警告で、`--publish` は公開上の問題で失敗しますが、全互換性警告を失敗にはしません。ビルド後に再検証し、入口・対象を確認して対象ホストで試験します。コンパイル前の成功は使用可能なパッケージの証明ではありません。

Rust では独立ディレクトリに `process-rust` または `native-rust` を生成します。両方 SDK の `Plugin` trait を実装して `ActionResult::summary` を返し、プロセス版は `tiktools_process_plugin!`、ネイティブ版は `tiktools_export_native_plugin!` と `cdylib` を使います。ネイティブ ABI・信頼は対象固有でホスト内実行です。devkit の target 構文でビルドし、生成入口パスを保持して私用ホストで試します。クラッシュ分離が適するならプロセス版を選びます。

```sh
tiktools-plugin new acme.process --template process-rust --sdk-path /absolute/path/tiktools-plugin-sdk/crates/tiktools-plugin-sdk --dir acme-process
tiktools-plugin new acme.native --template native-rust --sdk-path /absolute/path/tiktools-plugin-sdk/crates/tiktools-plugin-sdk --dir acme-native
tiktools-plugin build acme-process --release
tiktools-plugin validate acme-process --publish
tiktools-plugin build acme-native --release
tiktools-plugin validate acme-native --publish
```
