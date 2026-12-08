---
title: "Preparar superposiciones para OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "c2608142bd2ac49f50365f49d3582e49c24894023d05486cd43a3b6972094dfc"
translationRevision: "5632e1cf973a6cb04cf59919ed7bf6830dfc027e0945e4ccaf4105beb512d12f"
order: 10
---

# Preparar superposiciones para OBS {#prepare-overlays-for-obs}

## Objetivo y requisitos {#goal-and-prerequisites}

Diseña un widget legible, inspecciona su vista previa y conecta su fuente de navegador a OBS. Necesitas TikTools en ejecución, la capacidad de pasarela de overlays y OBS en el mismo equipo para la dirección de loopback predeterminada. La salida en directo también requiere el evento entrante pertinente o una fuente de ranking configurada.

<DocCallout title="Previsualiza primero el diseño" tone="tip">

Usa el editor de ejemplo para aprender los controles antes de configurar una emisión. Su vista previa ficticia ayuda a valorar el aspecto; no demuestra la entrega LIVE real ni la recepción en OBS.

</DocCallout>

## Diseñar y previsualizar {#design-and-preview}

<DocSteps>

1. **Elige un documento de widget.** Abre **Overlays**, lee el estado de la pasarela y elige un documento, o crea uno desde una plantilla inicial (seguidores, regalos, chat, compartidos, suscripciones, likes, ranking o revelación).
2. **Hazlo legible.** Edita la plantilla — HTML con clases Tailwind y valores como `{{name}}` o `{{count}}` (los botones de inserción ayudan) — y las opciones de comportamiento (tiempo visible, límites o ranking). Comprueba el contraste y el tamaño del texto a la resolución real de tu emisión.
3. **Inspecciona la vista previa y guarda.** La vista previa reproduce eventos de muestra con el renderizador real. **Guardar** valida y compila la plantilla; los problemas aparecen en el panel. Cambiar de documento con modificaciones sin guardar solicita descartarlas.

</DocSteps>

<DemoFrame scenario="overlays" locale="es" panel="overlays" title="Prueba el editor y la vista previa de overlays" />

<DocSteps>

1. **Copia la fuente.** En el panel de vista previa/fuente, usa el control de copia para obtener la URL de fuente utilizable. La URL mostrada oculta su credencial; mantén privada la URL copiada.
2. **Añádela a OBS.** Crea una fuente de navegador en OBS y pega la URL copiada. Mantén TikTools abierto y verifica un evento pertinente antes de depender de ella durante una emisión.

</DocSteps>

La pasarela predeterminada es `127.0.0.1:17452`. Una URL de loopback se refiere al equipo que ejecuta la fuente de navegador, así que copiarla a otro equipo no llega automáticamente a este host. Los widgets de ranking también requieren un ID de ranking seleccionado; consulta el [estado de los rankings](../points/rankings.md).

## Respaldo en la nube {#use-the-cloud-library}

La edición siempre ocurre en local. El botón **Respaldar en la nube** del editor guarda una copia del origen del documento (título, comportamiento y plantilla) como una revisión nueva en la nube. La nube nunca edita ni ejecuta plantillas; solo conserva respaldos que puedes restaurar en otro equipo desde la biblioteca Cloud.

Restaurar un respaldo (desde **Mis overlays** en la biblioteca Cloud, directamente o mediante un paquete) crea un documento local nuevo con el mismo contenido. El host vuelve a validar la plantilla al restaurar, así que un respaldo que ya no compila se reporta en lugar de romperse en silencio.

- **Imágenes** sube un archivo PNG, JPG o WebP de entre 1 byte y 512 KiB e indica el ID de la imagen nueva con su tamaño. En el editor, un elemento **Añadir imagen** toma ese ID y **Usar la última imagen subida** lo rellena por ti.
- **Comprobación de paquete** recibe un ID de paquete y **Comprobar** lista cada plugin, plantilla, perfil u overlay que contiene como Listo, Falta, No instalable, Cambió desde que se empaquetó o Sin registro activo. Comprobar no aplica nada. Si indica que el paquete se puede aplicar en este PC, **Aplicar paquete** lo ejecuta paso a paso; **Detener tras este paso** lo detiene y **Progreso de aplicación** muestra cada paso como En espera, En curso, Hecho, Fallido, Omitido o Interrumpido. Tras una interrupción, comprueba antes de reintentar y luego usa **Borrar este registro** para eliminar el registro.
- **Respaldar** copia solo el origen del documento. Las imágenes dentro de las plantillas son imágenes dinámicas del evento (arte de regalos y avatares), así que no hay nada más que subir.

## Resultado esperado y estado {#expected-result-and-status}

Están disponibles los documentos locales, los controles de la pasarela y los respaldos Cloud según las capacidades. Valida el widget en OBS y confirma la salida LIVE real en el sistema operativo previsto.

## Recuperación {#recovery}

Si falta salida, revisa el estado de la pasarela, las credenciales, la URL de la fuente y el documento seleccionado. Si la vista previa está en blanco, guarda el documento otra vez para que el host lo recompile. Informa de los errores de la pasarela mediante los [diagnósticos](../preferences/troubleshooting.md).

<DocCallout title="La URL de la fuente contiene una credencial" tone="warning">

No publiques su token en capturas ni en solicitudes de soporte. Usa la credencial del widget de la URL de fuente generada y verifica la recepción con un evento inocuo en la fuente de OBS prevista.

</DocCallout>

## Detalles de operación {#operational-details}

Instala por separado el plugin Event Gateway, habilítalo y comprueba que se está ejecutando antes de añadir fuentes OBS en directo. El estado del widget orienta la recuperación: missing → instalar; disabled → habilitar y revisar la disponibilidad; stopped → iniciar; credentialUnavailable → reiniciar la pasarela una vez; assetsMissing → reparar o reconstruir sus recursos de widgets empaquetados; starting → reintentar en breve; unreachable → revisar el puerto y el servicio de loopback. Un estado listo o una vista previa local no prueban ni un evento LIVE real ni la recepción en OBS.

<TourFrame id="overlay" locale="es" title="Guía interactiva: Overlays" />

<TourFrame id="overlayObs" locale="es" title="Guía interactiva: Overlay hacia OBS" />
