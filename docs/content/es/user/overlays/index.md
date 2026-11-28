---
title: "Preparar superposiciones para OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "26bcb4d26dba7b2457a16f838ef827da815b07ebafea36dc5dcbb15f16969987"
translationRevision: "5f36ad0bb27494212e8c474c996be85a740dd1928bc341a32f47a484b73bcd40"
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

1. **Elige un widget.** Abre **Overlays**, lee el estado de la pasarela y elige seguidores, regalos, chat, compartidos, suscripciones, likes o ranking.
2. **Hazlo legible.** Edita capas, texto visible, colores, espacios y opciones de avatar en el inspector de diseño. Comprueba el contraste y el tamaño del texto a la resolución real de tu emisión.
3. **Inspecciona la vista previa.** Repite la vista previa y revisa el diseño. Usa Deshacer/Rehacer para las ediciones locales y luego **Guardar**. Cambiar de tipo de widget con modificaciones sin guardar solicita descartarlas.

</DocSteps>

<DemoFrame scenario="overlays" locale="es" panel="overlays" title="Prueba el editor y la vista previa de overlays" />

<DocSteps>

1. **Copia la fuente.** En el panel de vista previa/fuente, usa el control de copia para obtener la URL de fuente utilizable. La URL mostrada oculta su credencial; mantén privada la URL copiada.
2. **Añádela a OBS.** Crea una fuente de navegador en OBS y pega la URL copiada. Mantén TikTools abierto y verifica un evento pertinente antes de depender de ella durante una emisión.

</DocSteps>

La pasarela predeterminada es `127.0.0.1:17452`. Una URL de loopback se refiere al equipo que ejecuta la fuente de navegador, así que copiarla a otro equipo no llega automáticamente a este host. Los widgets de ranking también requieren un ID de ranking seleccionado; consulta el [estado de los rankings](../points/rankings.md).

## Utilizar la biblioteca Cloud {#use-the-cloud-library}

Cuando el host expone las capacidades de overlays Cloud, abre la biblioteca desde Overlays. Consulta los diseños locales o **Mis overlays**, usa el editor para crear un overlay Cloud o abre un ID existente y revísalo. El editor Cloud admite texto, campos en directo, ilustraciones y dimensiones del lienzo; las subidas de imágenes usan su flujo aparte. Guardar un diseño local y crear o revisar uno en Cloud son operaciones distintas.

La ventana **Overlays Cloud** tiene hasta cuatro secciones: **Biblioteca** (los diseños integrados que puedes previsualizar), **Mis overlays** (tus overlays Cloud, ordenables por recientes o por nombre y que se abren con **Abrir en editor**), **Imágenes y paquetes** y **Editor Cloud**. Las dos últimas aparecen solo cuando el host las anuncia.

- **Imágenes** sube un archivo PNG, JPG o WebP de entre 1 byte y 512 KiB e indica el ID de la imagen nueva con su tamaño. En el editor, un elemento **Añadir imagen** toma ese ID y **Usar la última imagen subida** lo rellena por ti.
- **Comprobación de paquete** recibe un ID de paquete y **Comprobar** lista cada plugin, plantilla, perfil u overlay que contiene como Listo, Falta, No instalable, Cambió desde que se empaquetó o Sin registro activo. Comprobar no aplica nada. Si indica que el paquete se puede aplicar en este PC, **Aplicar paquete** lo ejecuta paso a paso; **Detener tras este paso** lo detiene y **Progreso de aplicación** muestra cada paso como En espera, En curso, Hecho, Fallido, Omitido o Interrumpido. Tras una interrupción, comprueba antes de reintentar y luego usa **Borrar este registro** para eliminar el registro.
- En el **Editor Cloud**, **Copiar URL de OBS** copia una URL de fuente de navegador para el overlay Cloud. Si el diseño es demasiado grande para una URL, quita elementos o acorta el texto. La URL de un overlay Cloud y la URL de la pasarela local resuelven casos de recuperación distintos, así que verifica cuál debe usar tu escena de OBS.

## Resultado esperado y estado {#expected-result-and-status}

Están disponibles los diseños locales, los controles de la pasarela y los flujos de editor/biblioteca Cloud según las capacidades. Un adaptador compartido de **Cambios** para overlays no está disponible en esta versión. Valida el diseño en OBS y confirma la salida LIVE real en el sistema operativo previsto.

## Recuperación {#recovery}

Si falta salida, revisa el estado de la pasarela, los recursos, las credenciales, la URL de la fuente y el tipo de evento seleccionado. Ante un conflicto de revisión Cloud, carga la revisión actual antes de volver a editar. Informa de los errores de la pasarela mediante los [diagnósticos](../preferences/troubleshooting.md).

<DocCallout title="La URL de la fuente contiene una credencial" tone="warning">

No publiques su token en capturas ni en solicitudes de soporte. Usa la credencial del widget de la URL de fuente generada y verifica la recepción con un evento inocuo en la fuente de OBS prevista.

</DocCallout>

## Detalles de operación {#operational-details}

Instala por separado el plugin Event Gateway, habilítalo y comprueba que se está ejecutando antes de añadir fuentes OBS en directo. El estado del widget orienta la recuperación: missing → instalar; disabled → habilitar y revisar la disponibilidad; stopped → iniciar; credentialUnavailable → reiniciar la pasarela una vez; assetsMissing → reparar o reconstruir sus recursos de widgets empaquetados; starting → reintentar en breve; unreachable → revisar el puerto y el servicio de loopback. Un estado listo o una vista previa local no prueban ni un evento LIVE real ni la recepción en OBS.

<TourFrame id="overlay" locale="es" title="Guía interactiva: Overlays" />

<TourFrame id="overlayObs" locale="es" title="Guía interactiva: Overlay hacia OBS" />
