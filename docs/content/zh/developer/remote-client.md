---
title: "远程客户端与恢复"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: "zh"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "e92e3a6aaa7ab8aaf82a2bcc35ecd6ac7707dc504cd69db6f5ba814650247576"
translationRevision: "0d54fd4d3ee5d24277495b4976d36ab8140366abfe06e247b1c968dbdbeccab8"
order: 90
---

# 远程客户端与恢复 {#remote-clients-and-recovery}

## 目标与前置条件 {#goal-and-prerequisites}

无需创建本地 LIVE 核心，即可从另一台设备控制主机。远程控制并未编译进主机或 CLI：它是可安装的 `tiktools.remote-control` 插件，自带 WSS 中继，并且仅通过受能力限制的 `host.call` 通道访问主机。你需要在主机上登录 Cloud、安装并启用该插件，并持有所有者批准的团队邀请（权限见[协作](collaboration.md)，其他路径见[传输方式](transports.md)）。

早先的 `tiktools remote inspect|pair` 命令、`--remote-profile` 与 `--fingerprint` 选项、配置文件、SDK 的 `remote-profiles` 特性以及 `RecoveryStream` 辅助类型均已不存在。`tiktools-desktop --controller` 和 `--remote-profile` 会在启动时被拒绝，并提示改用该插件。

## 启动插件网关 {#start-the-plugin-gateway}

参考实现是 [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote)。它是示例而非已打包的插件：正式包由外部插件仓库构建。其清单提供四个操作，插件安装并启动后可用 CLI 运行：

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` 检查主机通道，`start` 为已配对的主机和设备打开中继，`stop` 关闭中继，`status` 报告 `running` 或 `stopped`。插件的 **Remote Control** 页面上有同样的按钮。把 `HOST_ID` 和 `DEVICE_ID` 替换为注册主机和控制端后显示的标识符。

## 示例如何完成身份验证 {#how-the-example-authenticates}

插件从不接收承载令牌、`ControlApi` 句柄、Cookie 或原始设置。它通过 `host.call` 向主机请求两项内容：

1. `cloud.status` 返回非机密的 Cloud 来源。
2. `remote.controller.ticket` 返回短期、一次性的中继票据，由主机使用自己的 Cloud 会话签发。

凭此打开 `/api/v3/remote/socket`，发送票据，等待带 `controller` 角色的 `ready` 帧，然后把每个被接纳的 `command` 帧转发给 `remote.command.dispatch`。过期时间、策略修订和身份均由主机掌握，因此插件无法伪造控制端的授权。只会分派一份封闭的读取操作清单（LIVE 状态、工作流、自动化和比赛读取，以及积分信息与排行榜），其他操作一律拒绝。配对和授权通过 `remote.pair.list`、`remote.grant.list` 和 `remote.grant.revoke` 管理。中继连接只证明传输，绝不代表 RPC 权限。

## 保留命令身份 {#preserve-command-identity}

执行受支持的修改前，先读取资源及元数据。保留其基准修订、宿主实例和持久化命令 ID。提交后连接消失时，使用原始 ID 查询 `collaboration.commands.get`。回执是历史记录；当前资源需单独刷新。工作流程禁用/删除、积分调整及禁用且归作者所有的自动化草稿，各有不同契约和授权。

## 预期结果与状态 {#expected-result-and-status}

远程控制仍属实验性功能。启动中继、完成配对或链路就绪都不会授权任意编辑：插件每次调用都会获得全新、范围狭窄且有时限的会话。远程自动化读取只暴露封闭摘要，绝不暴露可编辑源码；远程启用/触发与本地所有者采纳仍是相互独立的操作。此版本的桌面端没有控制端窗口，也没有绑定配置的日志。

## 恢复方法 {#recover}

出现序列缺口时，使用协商好的订阅快照/恢复路径，并在身份变化时清除私有投影。重连后不要自动重放业务变更。如果中继套接字关闭，插件会记录原因，并保留其运行时直到你执行 `stop`；先运行 `stop` 再运行 `start`，这会申请新的票据。多台电脑上的真实验收必须与环回测试分开报告。

## 运行细节 {#operational-details}

先将可靠事件应用到对应快照/投影，再调用 `acknowledge`；提前确认会丢失恢复证据。重连时只可在宿主实例、订阅、会话及授权上下文相同的情况下续传。出现 gap、上下文变化、游标拒绝或浏览器因 gap 关闭时，应重新获取已授权快照并建立新订阅。不要从事件历史重放变更。不确定写入使用[元数据与原始命令流程](control-api.md#operational-details)。

本地 `event` 包含 `{topic,data?}`，无数据的变体可以省略 data。远程 `event.params` 是 ReliableEvent，含字符串序列、事件 ID、资源版本和 actor。`event.gap` 是独立方法。以下信封仅为格式示例，不表示可持久重放丢失副作用。

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## 命令行操作 {#command-line-operations}

本指南中的每个操作也可通过 CLI 使用——离线、可编写脚本、适合代理。用法行是解析器语法,在所有语言中保持英文。

<!--@include: ../../../.generated/cli-domain-web.zh.md-->

查看[完整命令参考](cli.md)了解约定、JSON 输出和破坏性操作标记。
