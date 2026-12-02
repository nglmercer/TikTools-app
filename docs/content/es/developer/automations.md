---
title: "Ejecución de automatizaciones y contratos de scripts"
docId: "developer.automations"
translationKey: "developer.automations"
locale: "es"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "5bbce43490f7cdd13b15c8828bdf6cae9b26bc2e4cac737d20a835f8970a0b26"
translationRevision: "9a244e8fd663afc85ee6b503275d7df1abe84ecb9fff0d94364a597c0f318c1d"
order: 150
---

# Ejecución de automatizaciones y contratos de scripts {#automation-execution-and-script-contracts}

## Objetivo y requisitos {#goal-and-prerequisites}

Implementa automatizaciones con descriptores del host y contratos de eventos generados. Trabaja en un perfil privado con efectos externos desactivados hasta probarlos intencionalmente. Conoce la [normalización](events.md) y los [metadatos de control](control-api.md); el editor Vue configura ejecución propiedad de Rust.

## Crear una regla mínima {#build-a-minimal-rule}

Una acción de comportamiento guarda un tipo configurado. Un evento selecciona disparador, filtros, enfriamiento e identificadores de acciones. Los workflows componen nodos y puertos versionados. Los descriptores integrados provienen del núcleo y los de plugins de sus manifiestos instalados. No copies otro catálogo de acciones al editor.

1. Selecciona un disparador emitido en `src/automation/contracts/generated/event-registry.generated.ts`.
2. Usa su muestra para elegir una ruta real como `event.user.uniqueId` o `event.data.giftName`.
3. Empieza con registro o una acción desactivada y prueba filtro/enfriamiento con un evento saneado.
4. Guarda mediante el coordinador nativo correspondiente, conservando candidato y versiones revisadas cuando proceda.

```sh
bun scripts/task.ts contracts
bun scripts/task.ts contracts --check
bun scripts/task.ts test bun automation
```

## Verificación desde la CLI {#cli-verification}

Con un host local en marcha, la CLI se comunica por IPC. Un agente puede comprobar una regla sin tocar el chat en vivo.

```sh
target/debug/tiktools automation list --kind event
target/debug/tiktools automation get <id>
target/debug/tiktools automation context --event-type tiktok.chat
```

Una prueba en seco evalúa los filtros e informa de lo que haría cada acción, sin ejecutar nada. La respuesta incluye `eventSource` (`live`, `sample`, `custom`), `eventData` (el payload realmente usado) y `pinned` (valores copiados de los filtros a la muestra).

Los filtros son el contrato en `crates/tiktools-core/src/services/automation/filters.rs`, reflejado para pruebas por `src/automation/behavior/filter-simulation.ts` y fijado caso por caso por `tests/fixtures/automation-filters/filter-corpus.json`. Cada operador de valor acepta `values: string[]` además de `quantifier` (`any` por defecto, `all`; las listas `neq` se normalizan a `all` = «ninguno de»), y un alias opcional `as`. Los candidatos ganadores de un registro coincidente se publican al renderizado de acciones como <code v-pre>{{ match.&lt;alias&gt; }}</code> / <code v-pre>{{ match.&lt;index&gt; }}</code>: acotados, saneados, inyectados después de reclamar el cooldown y nunca en proyecciones delegadas fuera de la lista explícita de campos `match.*`. Los registros también pueden llevar `anyOf`: hasta 4 grupos planos de hasta 12 filtros que se evalúan con OR entre sí mientras siguen en AND con `filters`; solo el primer grupo ganador aporta capturas.

```sh
target/debug/tiktools --json automation test --id <id>
target/debug/tiktools --json automation test --id <id> --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}'
```

Un disparo real publica el evento por el pipeline en vivo y **ejecuta las acciones**. Úsalo solo cuando el operador lo pida; revisa antes la prueba en seco.

```sh
target/debug/tiktools --json automation fire --trigger tiktok.chat --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}'
target/debug/tiktools --json automation fire --trigger tiktok.chat --event '{"type":"tiktok.chat","data":{"comment":"!play Daft Punk"}}' --record '<editor draft json>'
```

`api call automation.fire '<params>' --dry-run` valida los parámetros sin disparar; `api discover` y `api schema <method>` muestran el contrato vigente.

## Límite del script {#script-boundary}

`core.code` y los nodos script ejecutan QuickJS acotado. Reciben JSON `event`, `inputs` y `data`, alias de inputs. No tienen cargador Node, archivos, red, WebView ni base de datos. Mantén transformaciones deterministas y serializables; emplea acciones del host para HTTP, puntos, audio y plugins. Los límites de código/resultado y presupuesto de ejecución pertenecen al host, no a un temporizador del navegador.

## Resultado esperado y estado {#expected-result-and-status}

Las reglas guardadas ejecutan mediante el runtime y su intermediario de capacidades. Los procesadores añaden evidencia en `event.intel` sin reemplazar campos originales. Changes de Automations es revisión local, no sincronización de configuración de la cuenta. Variables revisadas tiene implementación nativa real; Changes de Overlays es otro seguimiento sin integrar.

## Recuperación {#recovery}

Ante conflictos, compara los registros actuales sin perder el candidato. Un borrador remoto permanece desactivado hasta revisión y transferencia de autoridad; inspeccionar una vista previa no autoriza ejecución. Los efectos externos inciertos requieren inspección y recuperación retenida. Repetir historial visual nunca debe disparar automatizaciones. Usa [plantillas](templates.md) para importaciones controladas y [pruebas](testing.md) para evidencia por límite.

## Detalles de operación {#operational-details}

El grafo siguiente usa puertos v1 de catálogo trigger → transform → log y está desactivado. Guárdalo como `docs-graph.json` y contrasta versiones/puertos con `automation.nodes.list`. `workflow save --record` persiste; `workflow get` y enable/disable con metadatos verifican estado guardado. Usa revisiones recién leídas. Guardar/habilitar no prueba ejecutor completo ni editor visual en todo build: el runtime normal de este checkout ejecuta Eventos/Acciones de comportamiento. Usa la plantilla de log de [plantillas](templates.md#operational-details), revísala, habilita intencionalmente ambos registros y prueba chat saneado para observar un efecto inocuo. Guardar grafo no demuestra ejecución LIVE.

Para enriquecimiento, instala/habilita TextIntel con `events.enrich`, revisa estado/métricas en Processors y ejecuta su muestra. Los procesadores de evidencia se ejecutan primero; los procesadores `stage: "decision"` con `events.decide` se ejecutan después en orden y pueden proponer decisiones tipadas, mientras el host controla la resolución de conflictos y la aplicación. Inspecciona evidencia como `event.intel.comment.spam.score` y crea una regla con la acción de control incorporada `core.decision`. En el editor es una acción configurable normal: elige la decisión, marca las casillas de destino (sin selección significa todos los destinos) y guarda. El editor escribe destinos canónicos como array; runtime y validación de borradores comparten un parser que también acepta cadenas legadas separadas por comas. `live.event` sigue siendo el flujo crudo de admisión; los consumidores que necesitan evidencia post-decisión usan `live.enriched-event`. La ausencia del campo no es evidencia falsa. Circuito abierto o saturación pueden omitir procesadores. Una muestra no valida LIVE completo.

Ante trabajo incierto consulta `automation.library.get`, `automation.definition.get`, `automation.adoption.get` o `automation.approval.get`. Conserva pending.commandId, identidad de host y candidato. Resuelve la operación original del diario (`*.resolve`); si es unknown, revisa estado actual antes de `*.review_unknown` con ID original y aceptación explícita. Adoptar exige revisión nueva de autoridad/dependencias, no basta inspect/preview. `automation.effects.get {effectId}` inspecciona efecto externo retenido: no autoriza despacho ni reintento ciego. Conserva lo desconocido para reconciliación operativa.

```json
{"schemaVersion":1,"id":"docs-example","name":"Docs","enabled":false,"nodes":[{"id":"start","type":"trigger.event","version":1,"position":{"x":0,"y":0},"config":{"eventType":"tiktok.chat"}},{"id":"text","type":"transform.template","version":1,"position":{"x":200,"y":0},"config":{"template":"docs-example"}},{"id":"log","type":"action.log","version":1,"position":{"x":400,"y":0},"config":{"message":"docs-example"}}],"edges":[{"id":"a","kind":"flow","source":"start","sourcePort":"flow","target":"text","targetPort":"flow"},{"id":"b","kind":"flow","source":"text","sourcePort":"flow","target":"log","targetPort":"flow"}]}
```

```sh
tiktools api call automation.nodes.list '{}' --json
tiktools workflow save --record "$(cat docs-graph.json)"
tiktools api call workflows.get '{"id":"docs-example"}' --include-meta --json
tiktools api call workflows.enable '{"id":"docs-example"}' --expected-revision REVISION --dry-run --json
tiktools api call automation.library.get '{}' --json
tiktools api call automation.adoption.get '{}' --json
```
