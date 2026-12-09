| Comando | Resumen |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | conectar a una sala en vivo |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | elegir una sala en vivo interactivamente |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | descubrir canales en vivo; funciona sin sesión |
| `tiktools live disconnect` | desconectar de la sala actual **destructivo** |
| `tiktools live status` | estado actual de la conexión |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | leer el historial acotado de eventos en vivo (memoria+disco, incluye suprimidos) |
