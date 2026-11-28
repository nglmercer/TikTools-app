---
title: "Revisar cambios según el área"
docId: "user.cloud.changes"
translationKey: "user.cloud.changes"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "88e8913c9511d2e32a45f3a477a4b91f33c6980e440a6e8a6f7d5348fba2a3a5"
translationRevision: "38acb39e537405d86db2c2923f69ba1300da3cad70c899772d38df1f06035dda"
order: 20
---

# Revisar cambios según el área {#review-changes-by-area}

## Objetivo y requisitos {#goal-and-prerequisites}

Comprende qué compara un panel **Changes** antes de restablecer, enviar o adoptar datos. Necesitas contenido local guardado. Las operaciones Cloud también requieren un host compatible, el modo de sincronización pertinente y una [cuenta autenticada](account.md). Los paneles con el mismo nombre no realizan necesariamente el mismo transporte.

## Revisar Eventos y Acciones localmente {#review-events-and-actions-locally}

1. Abre **Automations**, selecciona Events o Actions y entra en **Changes**.
2. Lee el aviso: esta área compara las definiciones actuales con una referencia conservada en este dispositivo. La primera visita con datos cargados crea esa referencia, por lo que puede no mostrar diferencias.
3. Selecciona un registro añadido, modificado o eliminado e inspecciona los valores anterior y posterior.
4. Usa **Mark as reviewed** únicamente para convertir la sección actual en la nueva referencia local. No sube definiciones ni aprueba ejecución delegada.
5. Usa **Reset** solo si deseas recuperar la referencia. Para un registro recién añadido, lo elimina; para uno modificado o borrado, restaura la definición conservada. Exporta antes si necesitas guardar el estado actual.

El adaptador de Eventos/Acciones no dispone de colección Cloud para definiciones individuales en esta versión. Una comparación limpia no constituye una copia en Cloud ni demuestra que otro equipo recibió tus cambios.

## Revisar Variables y Plugins explícitamente {#review-variables-and-plugins-explicitly}

Variables tiene intercambio nativo revisado: guarda localmente, consulta propuestas, inspecciona la comparación y envía, aplica/adopta o retira de forma explícita. Los valores secretos o bloqueados permanecen ocultos y no pueden enviarse por esa ruta. Guardar localmente nunca sube datos. Consulta [Variables](../automations/variables.md).

Changes de Plugins utiliza su espacio de sincronización compatible para selecciones y ajustes preparados. Publica por sección, sin un envío independiente por cada fila. Los ajustes muestran nombres de claves modificadas sin revelar valores; los conflictos permiten elegir la versión local o Cloud, sin mezclar campos arbitrariamente. Lee la acción de sección y el modo seleccionado antes de publicar.

Las superposiciones Cloud usan el flujo de creación/revisión de [biblioteca y editor](../overlays/index.md). Esta versión base no incluye un adaptador Changes compartido para ellas.

## Resolver un cambio de la biblioteca del propietario {#resolve-an-owner-library-change}

Importar o cambiar un perfil, aplicar, importar o eliminar una plantilla y las importaciones desde Cloud pasan por un único diálogo, **Revisar cambios de biblioteca**. La estructura de la aplicación lo monta una sola vez, así que se abre sea cual sea la página que inició la operación, y una revisión pendiente sigue abierta o se reanuda al navegar. **Cambios de biblioteca** conserva el historial y ofrece **Resolver cambio de biblioteca** cuando algo está pendiente.

1. Lee la línea de la operación en la parte superior (por ejemplo, Importar perfil) y las tarjetas de antes/después. El texto indica cuántos eventos y acciones se ven afectados; se aplican juntos como una operación atómica. Un registro nuevo se puede renombrar antes de guardarlo.
2. Selecciona **Aplicar cambios revisados** para confirmar. Cambiar de perfil solo modifica qué registros están activos: los registros fuera del perfil elegido se desactivan, no se eliminan.
3. Si la biblioteca guardada cambió después de iniciar la revisión, el diálogo lo indica y bloquea la aplicación. Selecciona **Leer biblioteca actual**, revísala y, si es correcta, **Usar esta biblioteca revisada**.
4. Si la operación ya se envió, el diálogo indica que no se enviará de nuevo. Consulta su resultado original, compara la biblioteca actual y cierra con **Conservar resultado original y cerrar**. Elige **Cancelar** para descartar una revisión que nunca se confirmó.

No crees una operación sustituta para esquivar un resultado sin confirmar; lee primero la biblioteca actual.

## Resultado esperado, estado y recuperación {#expected-result-status-and-recovery}

Están disponibles la comparación local y el intercambio nativo según capacidades en sus áreas respectivas. Las operaciones remotas dependen del servicio; no se implica aceptación en producción. Si una revisión caduca, actualiza y compara otra vez. Si el resultado no está confirmado, inspecciona estado e historial antes de crear otra operación. Un tiempo de espera agotado no demuestra que nada haya cambiado.

<TourFrame id="changes" locale="es" title="Demo de cloud" />

## Detalles de operación {#operational-details}

Antes de preparar/migrar v1 → v2, respalda datos y coordina versiones compatibles en todos los dispositivos. En setup prepara, comprueba compatibilidad y previsualiza; revisa conteos seleccionados, pendientes, conflictos y solo-v1 sin asumir sincronización. Exigir cabecera de época es irreversible para escrituras v2 de toda la cuenta y puede rechazar equipos antiguos. Un timeout de barrera es ambiguo; repetirla vuelve a avanzarla. Recarga estado de época/migración y vista previa antes de actuar. Leer época no prueba escrituras anteriores completadas.

La recuperación depende del modo: Changes de Eventos/Acciones compara referencias locales, sin escritura Cloud. Para Variables/Plugins revisados, recarga comparaciones caducadas y revisa revisión, cuenta e inventarios. Si faltan plugins, usa revisión/reparación de inventario en setup y otra vista previa. Ante intención incierta conserva ID/evidencia y consulta historia/estado; la recuperación técnica exige revisión nueva de entradas congeladas y revisión Cloud. Reanudar esa intención no envía por sí solo una escritura remota. Si no puedes reconciliar, detente sin crear mutación sustituta.
