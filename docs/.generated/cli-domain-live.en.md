| Command | Summary |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | connect to a live room |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | pick a live room interactively |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | discover live channels; works without a session |
| `tiktools live disconnect` | disconnect from the current room **destructive** |
| `tiktools live status` | current connection status |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | read the bounded live event history |
