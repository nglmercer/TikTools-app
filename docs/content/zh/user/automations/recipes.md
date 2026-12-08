---
title: "调整实用自动化配方"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: "zh"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
translationRevision: "f039ad97adb2855dd50f17d1c471fe04e5ee969f2217d8fb800fa6605d23072a"
order: 30
---

# 调整实用自动化配方 {#adapt-practical-automation-recipes}

## 目标与前置条件 {#goal-and-prerequisites}

将已验证的[日志规则](first-rule.md)改为精确匹配的响应。你需要当前配置以及已观察到的事件字段。先使用 `core.log` 操作；确认匹配及触发频率后，再换成其他效果。

## 匹配聊天命令 {#match-a-chat-command}

宿主会自动解析机器人风格的命令。当评论以 `!` `/` `-` `.` `$` `>` `?` 之一开头并紧跟一个单词时,`live.chat` 事件会携带三个额外字段:`event.data.command`(不带前缀的单词,已转小写)、`event.data.args`(单词之后的所有内容,已修剪)和 `event.data.prefix`(观众使用的字符)。普通聊天不含这些字段,而且宿主从评论本身派生它们,因此规则无需手动剥离前缀或比较大小写。 触发器选择器列出通用的 `live.*` 系列:这些规则已接收同类的所有 TikTok 事件,而平台特定的 `tiktok.*` 触发器及用其保存的规则继续照常工作。

创建一个 `live.chat` 事件,条件为 `event.data.command` 等于(`eq`)`hello` — 不带前缀、小写。记录:

```text
你好 {{ event.user.uniqueId }}
```

观众可以用任何大小写输入 `!hello`、`/hello` 或 `-hello`;规则全部匹配,因为命令词才是真正的判据。使用 `30` 秒的按用户冷却,既限制某个观众的连续触发,又让其他观众保有独立的机会。

对于带参数的命令,添加第二个条件 `event.data.args` 不等于(`neq`)空值,这样不带参数的裸命令就不会触发。在动作模板中以 <code v-pre>{{ event.data.args }}</code> 读取参数 — 点歌规则可将参数直接传给搜索动作,完全不需要去前缀配置。用 starts-with 过滤 `event.data.comment` 的旧规则继续照常工作。

仅限版主或订阅者的反应使用相同的字段规则：添加 `event.user.isModerator` 或 `event.user.isSubscriber`，并选择 `is-true`。当平台未报告该身份时，任一字段都可能为 `null` 或缺失，因此不要把 `is-false` 当作可靠的“不是版主”或“不是订阅者”条件，除非检查过的事件明确携带 `false`。

## 选择比较运算符 {#choose-a-comparison-operator}

每个运算符都将路径上的事件值与一个值或值列表进行比较。

| 运算符 | 比较 | 字母 |
| --- | --- | --- |
| `eq` | 精确相等; 两侧均为数字时按数值比较 | 区分大小写 |
| `neq` | 相等取反; 列表时读作"全非" | 区分大小写 |
| `in` | 整个值等于列表某一项,忽略首尾空格 | 不区分大小写 |
| `contains` | 值中任意位置的子串 | 不区分大小写 |
| `starts-with` | 值的前缀 | 不区分大小写 |
| `not-starts-with` | 前缀不存在; 列表时所有前缀都必须不存在 | 不区分大小写 |
| `gt` `gte` `lt` `lte` | 数值比较; 永不匹配纯文本 | — |
| `is-true` `is-false` | 布尔状态,不接受比较值 | — |

命令配方中的空文本技巧依赖此表:对空值的 `neq` 只有在字段含有真实文本时才通过,因为缺失或空字段会与空值相等。

## 记录符合条件的礼物 {#record-a-qualifying-gift}

创建 `tiktok.gift` 事件，条件为 `event.data.diamondCount` 大于或等于（`gte`）`10`。记录：

```text
收到 {{ event.user.uniqueId }} 送出的 {{ event.data.giftName }}
```

先检查真实礼物详情。礼物钻石值、重复次数和完成标志是不同字段。如果需要仅在连送完成时响应，先确认收到的载荷提供 `event.data.repeatEnd`，再使用布尔值 true 条件。仅凭名称筛选，不能推断每次连送完成只执行一次。

## 限制共享响应频率 {#bound-a-shared-reaction}

创建 `tiktok.follow` 事件，设置 `10` 秒全局冷却，并关联一个简短的日志操作。如果两位观众在该时间间隔内关注，全局冷却可能抑制后一次响应。需要每位观众分别享有触发额度时，改用按用户范围。

使用多个操作时，请排列好列表；每一步都必须执行时，保持全部操作模式。随机模式选择一个操作，不会随机排序并执行所有步骤。仅在后续步骤需要等待时添加 `core.delay`。

## 预期结果与状态 {#expected-result-and-status}

本地引擎支持这些触发器、字段筛选和冷却控件。运行应对应一个被接受的匹配事件，并受冷却和启用状态约束。提供商特有的行为仍需通过真实直播验证。

## 恢复方法 {#recovery}

配方失败时，请恢复到单个日志操作，查看载荷，并暂时简化条件。排查期间不要在繁忙直播中关闭限流。音频、积分、HTTP 和插件测试可能产生实际效果。添加这些依赖前，先检查[音频设置](../plugins/audio.md)、[变量](variables.md)和[运行诊断](../preferences/troubleshooting.md)。

在改动真实配置之前先交互式试用:

<DemoFrame scenario="automation" locale="zh" panel="automation" title="试用自动化工作区" />

<TourFrame id="automationEventChat" locale="zh" title="交互式指南：聊天事件和命令" />

<TourFrame id="automationEventGift" locale="zh" title="交互式指南：礼物事件" />

<TourFrame id="automationEventSocial" locale="zh" title="交互式指南：社交事件" />

<TourFrame id="automationEventRoom" locale="zh" title="交互式指南：房间事件" />

<TourFrame id="automationActionHttp" locale="zh" title="交互式指南：webhook 操作 (HTTP)" />

<TourFrame id="automationActionVars" locale="zh" title="交互式指南：操作中的变量" />
