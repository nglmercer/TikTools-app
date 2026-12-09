| 命令 | 摘要 |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | 连接到直播房间 |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | 交互式选择直播房间 |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | 发现直播频道；无需会话即可工作 |
| `tiktools live disconnect` | 断开当前房间的连接 **破坏性** |
| `tiktools live status` | 当前连接状态 |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | 读取有界直播事件历史（内存+磁盘，含被抑制的事件） |
