---
title: "安装与管理插件"
docId: "user.plugins.index"
translationKey: "user.plugins.index"
locale: "zh"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "1df2c0f55bbf108c633ad923d4d6a07c14b42c079fd62b5a684138a3c415cd98"
translationRevision: "db74663a672f6e435f2182bc2e7b1fc6fc02772e5367c86dcb8e21c749f71535"
order: 10
---

# 安装与管理插件 {#install-and-manage-plugins}

## 目标与前置条件 {#goal-and-prerequisites}

添加集成，审查其访问请求，并确认操作可用。桌面包需要兼容插件要求的操作系统、架构和宿主版本。远程目录及下载操作需要网络；部分基于账户的服务还需要[登录 Cloud](../cloud/account.md)。

## 启用前审查 {#review-before-enabling}

1. 打开 **插件**，查看已安装、探索或更新。探索仅请求插件条目。自动化模板与配置位于 [自动化](../automations/templates.md)。
2. 选择插件，检查描述、版本、兼容性及运行时。核对发布者、请求的能力或权限，不要只凭熟悉的显示名称判断。
3. 通过安装流程查看包预览。确认安装前，审查确切版本、签名信息、请求的访问权限，以及相对已安装版本的变化。
4. 等待包作业结果。下载、安装和启用是不同阶段；仅有目录卡片不代表运行时已就绪。
5. 打开插件的设置或连接面板。仅在指定字段中提供服务地址和凭据。如提供声明的连接检查，请使用它。
6. 启用插件，再检查操作类型或页面是否出现。关联功能强大的外部操作前，先创建范围有限的[日志规则](../automations/first-rule.md)。

插件可能运行原生代码或独立进程。进程边界可隔离崩溃，但不是操作系统沙箱。请安装来自可信发布者的软件。有效签名标识经过验证的包来源，但不代表每种效果都适合你的工作流程。

## 选择插件如何更新 {#choose-how-plugins-update}

更新行为分为两个层级。对所有插件，打开 **Plugins**，再打开目录的工具菜单，然后选择 **偏好设置**：

- **渠道** 选择 **稳定版** 或 **测试版**。
- **自动更新** 为以下之一：**从不检查**、**通知我**、**自动安装修复更新** 或 **自动安装修复和功能更新**。
- **检查间隔** 设置间隔，范围为 1 至 168 小时。
- **允许安装本地包** 允许从磁盘安装 `.plugin` 文件。

要为通过注册表安装的某个插件覆盖默认值，打开其详情，进入 **版本**，修改它自己的渠道和自动更新设置，或选择 **保留此版本（固定）** 让它不再升级。命令行中有同样的控制：`tiktools plugin policy`、`plugin pin` 和 `plugin unpin`。需要新权限或升级至新主版本的更新，无论如何设置，始终等待你审查。

## 服务器连接与 Cloud Webhook {#server-connections-and-cloud-webhooks}

需要与外部服务通信的插件，会把该服务的地址和凭据保存在 **连接** 页的 **服务器连接** 面板中。选择一个服务器即可编辑其设置并运行连接测试。

当主机宣告支持 Cloud 集成时，**服务器** 旁会出现 **Webhook** 区域。它让外部服务可以向你的账户发送事件：

1. 输入 1 至 120 个字符的连接名称，然后选择 **创建 Webhook**。
2. 立即复制投递地址和签名密钥。密钥只显示一次：使用 **复制密钥**，把它存放在外部服务保存签名密钥的位置，然后选择 **完成**。
3. 每个连接会显示为 **有效** 或 **已撤销**。**事件** 列出它最近收到的投递，**断开连接**（随后选择 **确认断开**）会撤销它。

Webhook 需要[登录 Cloud](../cloud/account.md)，并且独立于插件的服务器设置和你的 TikTok 连接。

## 你可能遇到的插件 {#plugins-you-may-find}

这些可选插件发布在单独的插件仓库中。Explore 实际提供的内容取决于你使用的注册表，因此请先检查版本和所请求的访问权限。

| 插件 | 功能 | 设置说明 |
| --- | --- | --- |
| Hotkeys (`hotkeys`) | 发布全局快捷键和按键序列事件（`hotkey.pressed`），供自动化作为触发器，并以 `hotkey.status` 报告监听器状态。 | 仅限桌面端。它使用原生扩展，启用前请审查其信任级别。 |
| Minecraft Server (`minecraft.server`) | 通过 CommandAPI 模组控制本地 Minecraft 服务器：给予物品、生成生物、施加效果、更改天气、发送消息和运行命令。 | 设置 **Server URL**；除非在游戏中固定，否则每次启动 Minecraft 端口都会变化。没有连接探测，请使用操作测试。 |
| PEAK Game (`peak.game`) | 通过本地 PEAKapi 控制 PEAK：生成物品、实体和危险物，并清除 API 创建的内容。 | 先用 BepInEx 和 PEAKapi 启动一次 PEAK，然后在其连接页面使用 **Connect automatically** 导入令牌。 |
| R.E.P.O. Game (`repo.game`) | 通过本地 REST API 控制 R.E.P.O.：生成敌人、物品、贵重物品和升级，治疗或复活玩家，并清除 API 生成的敌人。 | 先用 REPOapi 启动一次 R.E.P.O.，然后在其连接页面使用 **Connect automatically**。 |
| Sonora (`sonora`) | 控制正在运行的 Sonora 音乐播放器：搜索并播放、搜索并加入队列、播放、暂停、下一首和上一首。 | 将套接字路径留空即可使用播放器默认的控制套接字。 |
| Text Intelligence (`textintel`) | 预过滤处理器：在自动化过滤器运行之前，用本地引擎分析聊天评论和观众名称。注释出现在 `event.intel` 下，原始字段不会被修改。 | 在其设置中选择分析内容。分析失败时，原始事件原样通过。 |

## 预期结果与状态 {#expected-result-and-status}

包审查、安装作业、插件偏好设置及版本管理均可使用。实际操作取决于安装的清单、宿主能力及外部服务。事件处理器有自己的面板，可为事件添加可选分析字段；原始字段仍与之区分。

## 恢复方法 {#recovery}

安装失败时，阅读作业错误，检查兼容性、签名、运行时或下载问题。不要为了消除错误而降低验证要求。更新导致问题时，检查保留版本，并在可用时回滚。禁用或卸载插件前，审查依赖它的自动化。移除插件数据与配置前，请做好[备份](../preferences/backups.md)。

<TourFrame id="plugin" locale="zh" title="演示：插件" />

## 命令行操作 {#command-line-operations}

本指南中的每个操作也可通过 CLI 使用——离线、可编写脚本、适合代理。用法行是解析器语法,在所有语言中保持英文。

<!--@include: ../../../../.generated/cli-domain-plugin.zh.md-->

<!--@include: ../../../../.generated/cli-domain-registry.zh.md-->

<!--@include: ../../../../.generated/cli-domain-processor.zh.md-->

查看[完整命令参考](../../developer/cli.md)了解约定、JSON 输出和破坏性操作标记。

<TourFrame id="pluginSetup" locale="zh" title="交互式指南：配置插件" />
