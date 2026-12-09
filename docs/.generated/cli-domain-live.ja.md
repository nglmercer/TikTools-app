| コマンド | 概要 |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | ライブルームに接続 |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | ライブルームを対話的に選択 |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | ライブチャンネルを発見；セッションなしで動作 |
| `tiktools live disconnect` | 現在のルームから切断 **破壊的** |
| `tiktools live status` | 現在の接続状態 |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | メモリ+ディスクのライブイベント履歴を読む（抑制されたイベントを含む） |
