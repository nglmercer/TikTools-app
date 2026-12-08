---
title: "Adaptar recetas de automatización"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
translationRevision: "5805fc1c21e7cc3c9c71bd97d9c9b08ab49bc154c941cf6f27192cd0d71708dd"
order: 30
---

# Adaptar recetas de automatización {#adapt-practical-automation-recipes}

## Objetivo y requisitos {#goal-and-prerequisites}

Convierte una [regla de registro](first-rule.md) funcional en reacciones con condiciones concretas. Necesitas un perfil activo y campos de eventos observados. Comienza con acciones `core.log`; sustituye su efecto únicamente después de confirmar coincidencias y frecuencia.

## Reconocer un comando de chat {#match-a-chat-command}

El host analiza los comandos estilo bot por ti. Cuando un comentario empieza con uno de `!` `/` `-` `.` `$` `>` `?` seguido inmediatamente de una palabra, el evento `live.chat` lleva tres campos extra: `event.data.command` (la palabra sin prefijo, en minúsculas), `event.data.args` (todo lo que sigue a la palabra, sin espacios sobrantes) y `event.data.prefix` (el carácter que usó el espectador). El chat normal no lleva ninguno, y el host los deriva del propio comentario, así que una regla nunca limpia prefijos ni compara mayúsculas a mano. El selector lista la familia genérica `live.*`: esas reglas ya reciben cada evento de TikTok de su tipo, mientras los disparadores `tiktok.*` específicos de plataforma y las reglas guardadas con ellos siguen funcionando igual.

Crea un evento `live.chat` con `event.data.command` igual (`eq`) a `hello` — sin prefijo, en minúsculas. Registra:

```text
Hola {{ event.user.uniqueId }}
```

Los espectadores pueden escribir `!hello`, `/hello` o `-hello` con cualquier capitalización; la regla coincide con todos porque la palabra del comando es la verdadera llave. Usa una espera por usuario de `30` segundos: limita la repetición de un espectador y permite que otro tenga su oportunidad independiente.

Para un comando con argumentos, añade una segunda condición `event.data.args` distinto (`neq`) de un valor vacío, así el comando a secas sin argumentos no se dispara. Lee los argumentos en las plantillas de acción como <code v-pre>{{ event.data.args }}</code> — una regla de petición de canciones los pasa directamente a su acción de búsqueda, sin configuración de limpieza de prefijos. Las reglas antiguas que filtran `event.data.comment` con starts-with siguen funcionando igual.

Las reacciones solo para moderadores o suscriptores usan la misma regla de campo: añade `event.user.isModerator` o `event.user.isSubscriber` con `is-true`. Cualquiera de los dos campos puede ser `null` o estar ausente cuando la plataforma no informa ese rol, así que no uses `is-false` como una puerta fiable de «no es moderador» o «no es suscriptor» salvo que los eventos inspeccionados lleven explícitamente `false`.

## Elegir un operador de comparación {#choose-a-comparison-operator}

Cada operador compara el valor del evento en su ruta contra un valor o una lista de valores.

| Operador | Comparación | Letras |
| --- | --- | --- |
| `eq` | Igualdad exacta; numérica si ambos lados se leen como números | Distingue mayúsculas |
| `neq` | Igualdad invertida; con lista se lee «no es ninguno de» | Distingue mayúsculas |
| `in` | El valor completo iguala una entrada de la lista, ignorando espacios alrededor | No distingue mayúsculas |
| `contains` | Subcadena en cualquier parte del valor | No distingue mayúsculas |
| `starts-with` | Prefijo del valor | No distingue mayúsculas |
| `not-starts-with` | Prefijo ausente; con lista, todos los prefijos deben estar ausentes | No distingue mayúsculas |
| `gt` `gte` `lt` `lte` | Comparación numérica; nunca coincide con texto plano | — |
| `is-true` `is-false` | Estado booleano, no toma valor de comparación | — |

El truco del texto vacío de la receta de comandos depende de esta tabla: `neq` contra un valor vacío solo pasa cuando el campo contiene texto real, porque un campo ausente o vacío compara igual que él.

## Registrar un regalo que cumpla el umbral {#record-a-qualifying-gift}

Crea un evento `tiktok.gift` con `event.data.diamondCount` mayor o igual (`gte`) a `10`. Registra:

```text
Regalo {{ event.data.giftName }} de {{ event.user.uniqueId }}
```

Inspecciona primero los detalles reales. El valor en diamantes, las repeticiones y el indicador de finalización son campos distintos. Si necesitas reaccionar solo al finalizar, comprueba que llega `event.data.repeatEnd` y añade la condición booleana verdadera. Un filtro por nombre no garantiza una ejecución por combo terminado.

## Limitar una reacción compartida {#bound-a-shared-reaction}

Crea un evento `tiktok.follow` con espera global de `10` segundos. Vincula una acción de registro breve. Si dos espectadores siguen durante ese intervalo, la espera global puede omitir la segunda reacción. Usa el ámbito por usuario si cada espectador necesita un límite independiente.

Para varias acciones, ordena la lista y conserva el modo de todas las acciones cuando necesites cada paso. El modo aleatorio elige una acción; no ejecuta todos los pasos en orden aleatorio. Añade `core.delay` únicamente cuando los pasos posteriores deban esperar.

## Resultado esperado y estado {#expected-result-and-status}

Estos disparadores, filtros y tiempos de espera están disponibles en el motor local. Una ejecución debe corresponder a un evento aceptado y coincidente, sujeto a la espera y los interruptores. La aceptación del proveedor todavía requiere una comprobación LIVE real.

## Recuperación {#recovery}

Si falla una receta, vuelve a una sola acción de registro, inspecciona los datos y simplifica temporalmente las condiciones. Evita quitar los límites durante una emisión concurrida. Las pruebas de audio, puntos, HTTP y plugins pueden producir efectos reales. Consulta [audio](../plugins/audio.md), [variables](variables.md) y [diagnósticos](../preferences/troubleshooting.md) antes de añadir esas dependencias.

Pruébalo interactivamente antes de tocar tu configuración real:

<DemoFrame scenario="automation" locale="es" panel="automation" title="Prueba el espacio de automatizaciones" />

<TourFrame id="automationEventChat" locale="es" title="Guía interactiva: Eventos de chat y comandos" />

<TourFrame id="automationEventGift" locale="es" title="Guía interactiva: Eventos de regalo" />

<TourFrame id="automationEventSocial" locale="es" title="Guía interactiva: Eventos sociales" />

<TourFrame id="automationEventRoom" locale="es" title="Guía interactiva: Eventos de sala" />

<TourFrame id="automationActionHttp" locale="es" title="Guía interactiva: Acciones webhook (HTTP)" />

<TourFrame id="automationActionVars" locale="es" title="Guía interactiva: Variables en acciones" />
