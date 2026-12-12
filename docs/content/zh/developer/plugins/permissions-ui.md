---
title: "插件权限与隔离 UI"
docId: "developer.plugins.permissions-ui"
translationKey: "developer.plugins.permissions-ui"
locale: "zh"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "f875350884392ecdbe013bef006450d8958e573be7e9bb3c09f78a0e7b3f9de0"
translationRevision: "6699a91fd5fc748c3706bff57df9d58f40d4fd4a2249dc86ae9272ff79484420"
order: 270
---

# 插件权限与隔离 UI {#plugin-permissions-and-isolated-ui}

## 目标与前置条件 {#goal-and-prerequisites}

公开配置和有明确意图的宿主效果，同时不将插件脚本导入主应用。使用已验证清单、匹配的插件 SDK/UI 包及私有测试宿主。先阅读[运行时信任](runtimes.md)：清单能力并不是针对原生库或进程可执行文件的操作系统沙箱。

## 声明范围有限的贡献 {#declare-a-narrow-contribution}

通过清单 JSON schema 和 UI 提示描述操作字段/设置。简单声明式页面渲染可信的宿主组件。`events.publish` 控制事件意图；宿主音频还要求 `audio.play` 能力及 `audio.output` 权限。请查阅规范的[清单 schema](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/1a7a3504dbe534d9c773df1947347089de57ac56/packages/plugin-sdk/plugin.schema.json)和 Rust 解析器，不要在文档中复制完整权限列表。

声明式页面可以随附 `recipes.css`；安装器会使用同一个 utility 管线编译这些规则，并将每个选择器限制在页面子树内。节点是数据，因此没有 `class` 属性：请为节点提供稳定的 `key`，并以渲染后的 `[data-plugin-node="key"]` 句柄为目标，用 `@apply` 组合 utility。由于该样式表会进入拥有特权的宿主文档，外部资源加载以及 `@keyframes`、`@font-face`、`@property`、`@layer` 等文档级全局 CSS 会被拒绝而不是执行。

处理器需要声明其增强贡献，并返回无副作用的注释/视图/日志。领域观察者需要 `events.subscribe`，通过有界投递接收稳定封装，而非内部 Rust 事件枚举或任意传输句柄。

## 构建隔离的自定义页面 {#build-an-isolated-custom-page}

清单中带 `apiVersion:1` 和 `mode:"webview"` 的 `ui` 指向 `ui/` 下受约束的 HTML 入口。`webview-ui` 模板使用安装时编译的 Vue 单文件组件，无需 JavaScript 构建步骤。主应用承载一个不透明来源、允许脚本的框架；可选弹出窗口使用受限原生代理。自定义脚本绝不在主 Vue 运行时中执行。

单文件组件可以导入 `ui/` 内相对的 `.js` 和 `.ts` 辅助模块。安装器会把可达辅助模块镜像到 `__tiktools/sfc/`，用同一个编译器移除 TypeScript 类型，并重写静态导入、再导出和动态导入。无扩展名文件与 `index` 模块会被解析；当不存在 `.js` 文件时，显式 `.js` 指定符也可以指向同级 `.ts` 文件。只有获批的第一方模块 `@tiktools/plugin-ui`、`/tour`、`/icons`、`/kit`、`/guides` 和 `/jsx-runtime` 可作为裸包导入解析。TypeScript JSX/TSX 渲染代码会在安装期间转换为 Vue 运行时调用。其他包导入、资源导入、查询/片段后缀以及 `ui/` 之外的文件不属于免构建契约：引用它们的组件会带着安装警告被跳过，而不是作为损坏页面写入缓存。

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
window.addEventListener('pagehide', stop, { once: true });
```

宿主提供插件身份，客户端不能选择其他插件 ID。代理方法仅限自身设置、操作、选项、事件以及语言/主题。页面未通过代理打开时，会明确失败。即使按钮写着测试，从页面执行操作也会产生真实效果。

## 预期结果与状态 {#expected-result-and-status}

声明式渲染、内联框架和原生弹出窗口均已有契约及测试。CORS/CSP、来源窗口绑定和原生代理允许列表共同执行边界；Shadow DOM 不承担此职责。WebKitGTK 不可配置的 IPC 属性无需删除，因为原生处理器本身已受限制。

## 恢复与验证 {#recover-and-verify}

框架空白时，先检查资源路径、CSP 和不透明来源 CORS，再考虑放宽策略。出现 `broker unavailable` 时，验证承载上下文。运行 `bun scripts/task.ts test bun plugin-ui` 和 `bun scripts/task.ts test web plugin-webview-host`。[代理包](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/1a7a3504dbe534d9c773df1947347089de57ac56/packages/plugin-ui/src/broker.ts)负责封装/版本行为及释放语义。

## 运行细节 {#operational-details}

证据处理器必须同时声明 `processorTypes` 和 `events.enrich` 能力；决策处理器使用 `stage: "decision"` 和 `events.decide` 能力。声明式包不执行处理器代码，因此会跳过。先安装并启用包，检查就绪状态，再测试事件样本。请参考 TextIntel 清单和 SDK 的 `Plugin::enrich`，而非仅声明式清单。参见[处理器操作流程](../automations.md#operational-details)。

返回 Promise 的调用在无 broker 时失败，但顶层页面的 `subscribe` 返回空的取消订阅函数，iframe 订阅错误也会忽略。应检查 `broker.transport()`，并调用 `getSettings()` 等方法，显示其拒绝错误；订阅不是连接探针。使用下方确切命令验证隔离。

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
