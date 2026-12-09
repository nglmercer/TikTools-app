| Commande | Résumé |
| --- | --- |
| `tiktools live connect --unique-id <id> [--session-cookie <cookie>&#124;--guest] [--room-id <id>]` | se connecter à une salle en direct |
| `tiktools live pick [--session-cookie <cookie>&#124;--guest]` | choisir une salle en direct interactivement |
| `tiktools live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]` | découvrir les chaînes en direct ; fonctionne sans session |
| `tiktools live disconnect` | se déconnecter de la salle actuelle **destructif** |
| `tiktools live status` | état actuel de la connexion |
| `tiktools live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]` | lire l'historique borné des événements en direct (mémoire+disque, y compris les supprimés) |
