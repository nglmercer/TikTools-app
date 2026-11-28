---
title: "Configurar reglas de puntos"
docId: "user.points.rules"
translationKey: "user.points.rules"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "7a5005919428a41f471ef978adcefa865ab0ffb09f8d80cff8fee2b0464773ef"
translationRevision: "c304fe489d166895af9b59f741bc0ec635c80e667a36a3fa1990cf7230f0678c"
order: 10
---

# Configurar reglas de puntos {#configure-point-rules}

## Objetivo y requisitos {#goal-and-prerequisites}

Elige cómo la actividad entrante genera tu moneda local y luego verifica una asignación sencilla. Necesitas TikTools en ejecución y un creador conocido para una comprobación LIVE posterior. Las reglas de puntos y las acciones de automatización son independientes: una regla puede asignar puntos aunque no hayas creado ninguna automatización.

<DocCallout title="Prueba una fuente cada vez" tone="tip">

Empieza solo con el chat y un punto por mensaje. Así es fácil comprobar el saldo esperado antes de añadir regalos, likes o bonificaciones de suscriptor. Son puntos locales de la aplicación, no moneda de TikTok ni una promesa de pago.

</DocCallout>

## Definir cómo se obtienen puntos {#set-the-earning-policy}

<DocSteps>

1. **Nombra la moneda.** Abre **Puntos**, localiza **Reglas de puntos** y elige un **Nombre de la moneda** reconocible, por ejemplo `Estrellas`.
2. **Elige las fuentes.** Cada fuente tiene su propia tasa e interruptor: Monedas de regalos, Mensajes de chat, Me gusta, Compartidos, Follows y Entradas. Para la primera comprobación, activa solo **Mensajes de chat** con `1` punto. Deja **Bono de suscriptor** en `0`.
3. **Define la progresión de niveles.** Configura **Puntos por nivel**, por ejemplo `100`. El editor exige un mínimo de `10`; las tasas no pueden ser negativas.
4. **Guarda la política.** Pulsa **Guardar reglas** y espera la confirmación. **Descartar** recupera la configuración guardada mientras sigues editando.

</DocSteps>

<DemoFrame scenario="points" locale="es" panel="points" title="Explora las reglas y los saldos de puntos" />

Conecta desde [Conexiones](../live/connections.md), observa un mensaje de chat nuevo en el [feed](../live/feed.md), pulsa **Actualizar clasificación** y busca a ese espectador.

Las tasas de regalos y likes usan las cantidades de contribución recibidas. Por ejemplo, una contribución de `10` likes con una tasa de `0.1` puntos por like produce `1` punto antes de cualquier bonificación aplicable. Una fila mostrada en el feed no equivale necesariamente a una unidad de contribución. Cambiar las tasas establece la política de las asignaciones posteriores; no recalcula el pasado.

## Resultado esperado y estado {#expected-result-and-status}

Están disponibles las reglas locales, los saldos de los espectadores y los controles manuales de añadir o descontar. Con la configuración aislada de chat, un chat nuevo aceptado debería aumentar en uno el saldo de su espectador. Los niveles siguen el valor configurado de puntos por nivel.

<DocCallout title="Compara el saldo resultante" tone="info">

Una automatización que también asigne puntos puede sumar una segunda asignación. Si un espectador recibe más que el punto aislado del chat, revisa las fuentes habilitadas y las automatizaciones activas.

</DocCallout>

## Recuperación {#recovery}

Comprueba primero el interruptor de la fuente, la tasa guardada y el identificador del espectador. Los controles de reinicio se bloquean durante conexiones LIVE activas o en curso. Desconecta antes de un reinicio planificado, lee su confirmación y conserva una [copia con la aplicación cerrada](../preferences/backups.md) antes de borrar saldos acumulados.

## Detalles de operación {#operational-details}

<DocCallout title="Entiende el alcance del reinicio" tone="warning">

El menú de una fila reinicia a un espectador a 0 puntos y nivel 1 y añade un marcador de reinicio. **Restablecer todos los puntos** afecta a todos los espectadores guardados en esta instalación, de todos los creadores: pone todos los saldos a 0 y los niveles a 1 y elimina el historial de transacciones de puntos. Conserva los registros de espectadores y los contadores acumulados, y no limpia el feed ni Analíticas. Desconecta el LIVE, exporta una copia con la aplicación cerrada y lee el alcance antes de confirmar.

</DocCallout>

Los ajustes manuales positivos usan el bono de suscriptor guardado: +100 con un bono del 50 % otorga +150 a un suscriptor. Un ajuste de −100 no recibe ese bono; los saldos se detienen en cero. Comprueba el saldo resultante en lugar de asumir que el delta introducido es exacto. La tabla solo busca en su instantánea de los 100 primeros; no encontrar un nombre no demuestra que el espectador no tenga un registro guardado.

## Operaciones de línea de comandos {#command-line-operations}

Cada operación de esta guía también está disponible desde la CLI: sin conexión, scriptable y apta para agentes. Las líneas de uso son sintaxis del parser y permanecen en inglés en todos los idiomas.

<!--@include: ../../../../.generated/cli-domain-points.es.md-->

Consulta la [referencia completa de comandos](../../developer/cli.md) para las convenciones, la salida JSON y los marcadores de operaciones destructivas.

<TourFrame id="points" locale="es" title="Guía interactiva: Puntos" />
