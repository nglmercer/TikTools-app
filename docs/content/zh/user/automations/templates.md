---
title: "导入模板与管理配置"
docId: "user.automations.templates"
translationKey: "user.automations.templates"
locale: "zh"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "57fc8b4820dc7176ec53095a0591af7b18ff6cf07931197ac568a7b39bb367be"
translationRevision: "7205c1492d195ae647c9f5fe8269868baaeec201b324bcea4465c599515e319e"
order: 50
---

# 导入模板与管理配置 {#import-templates-and-manage-profiles}

## 目标与前置条件 {#goal-and-prerequisites}

复用已审查的单条规则或一组规则，同时避免意外激活效果。你需要 **自动化**、可信的 JSON 文件或目录条目，以及其中操作所需的插件。替换既有设置前，请导出当前配置。

## 选择正确的入口 {#choose-the-right-surface}

`.tiktemplate.json` 文档描述一个事件及其操作，`.tikprofile.json` 文档则将多个模板归组。在自动化中打开模板对话框，可使用内置或自定义模板、Cloud 模板库或手动模板导入。使用配置工具栏创建、选择、导出配置或手动导入配置。**插件 → 探索** 浏览的是插件；模板与配置应在此处管理。

## 审查与导入 {#review-and-import}

1. 打开对应的导入对话框，选择文件或粘贴支持的 JSON。继续前先核对暂存的名称与来源。
2. 模板需检查触发器、操作类型和参数；配置还需检查条目数量及共有参数。
3. 将示例目标、媒体路径及观众标识符替换为适合自己环境的值。不要将凭据粘贴到打算分享的文件中。
4. 明确执行应用或导入，并等待结果。不要假定导入定义处于禁用状态，应检查审核中的 enabled 值。随后选择它们，逐一审查操作和事件，再明确启用需要的项目。
5. 先进行仅写日志的测试，或先检查定义。HTTP、音频、积分或插件测试可能产生实际效果。
6. 确认切换前，审核目标成员将启用、其余记录将禁用，包括独立记录及原先禁用的目标成员。副作用仍需触发器/条件；这不是 Cloud 同步。

<code v-pre>{{ params.giftName }}</code> 等参数会在应用模板时解析。<code v-pre>{{ event.user.uniqueId }}</code> 等运行时引用保留到每个事件发生时处理，而[全局变量](variables.md)在执行时提供共用的已保存值。

已安装的插件也可以向此目录提供只读规则模板。只要插件处于已安装、已启用且可用的状态，这些模板就会合并进来，与宿主模板一起显示，但不会成为用户拥有的副本；禁用或卸载插件后它们会消失。请通过插件管理它们，而不是删除自定义模板。窗口宽度小于 600 px 时，模板卡片会折叠为仅显示图标；需要比较描述时，请使用搜索或加宽窗口。

## 预期结果与状态 {#expected-result-and-status}

本地模板和配置的导入、导出入口均可使用。浏览 Cloud 需要对应的宿主能力及账户或服务。目录预览不能证明操作的外部服务正常。缺少插件时，导入定义可能在完成安装配置前无法使用。

## 恢复方法 {#recovery}

JSON 无效时，请依据报告的解析错误及预期文档类型修正；重命名任意 JSON 文件并不能转换其格式。修订冲突时，请先刷新已保存的规则库再应用。保留导出的正常配置；配置导出不包含哪些数据，请参阅[备份](../preferences/backups.md)。

## 运行细节 {#operational-details}

手动模板导入先保存目录文档；应用模板才创建关联动作/事件。解析器在缺少 `enabled` 时默认 true，应用流程保留这些值。手动配置导入也将条目交给所有者审核。Cloud 目录模板导入保存模板；Cloud 配置导入携带来源信息准备配置变更。不能因来源或预览成功就断言全部禁用。检查最终比较及已保存状态。CLI 导入应明确使用 `tiktools template import file.tiktemplate.json --disabled` 或 `tiktools template profile-import file.tikprofile.json --disabled`。

切换配置会改变启用状态：确认后启用目标成员，禁用所有非成员动作/事件，包括独立记录。目标中原先禁用的成员可能重新启用。确认前检查两类清单。实际副作用仍要求匹配触发器、条件及可用运行时；切换本身不发送 Cloud 同步。

在改动真实配置之前先交互式试用:

<DemoFrame scenario="automation" locale="zh" panel="automation" title="试用自动化工作区" />

## 命令行操作 {#command-line-operations}

本指南中的每个操作也可通过 CLI 使用——离线、可编写脚本、适合代理。用法行是解析器语法,在所有语言中保持英文。

<!--@include: ../../../../.generated/cli-domain-template.zh.md-->

查看[完整命令参考](../../developer/cli.md)了解约定、JSON 输出和破坏性操作标记。

<TourFrame id="automationTemplates" locale="zh" title="交互式指南：规则模板" />
