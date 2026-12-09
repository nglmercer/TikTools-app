| Comando | Resumo |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | conectar a uma sala ao vivo |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | escolher uma sala ao vivo interativamente |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | descobrir canais ao vivo; funciona sem sessão |
| `tiktools live disconnect` | desconectar da sala atual **destrutivo** |
| `tiktools live status` | estado atual da conexão |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | ler o histórico limitado de eventos ao vivo (memória+disco, inclui suprimidos) |
