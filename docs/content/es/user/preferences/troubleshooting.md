---
title: "Diagnosticar una operación fallida"
docId: "user.preferences.troubleshooting"
translationKey: "user.preferences.troubleshooting"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "3035dcf0892f1fba747ab104ed683152b03d356b67d7718e656d0110c9369aa7"
translationRevision: "6b2790e9599bb09f688e7e327c9e01c9e427bcb170c9411272479220bd3cf475"
order: 30
---

# Diagnosticar una operación fallida {#diagnose-a-failed-operation}

## Objetivo y requisitos {#goal-and-prerequisites}

Identifica el componente que falla y reúne un informe útil sin repetir efectos continuamente. Necesitas la versión, la hora aproximada y la operación intentada. Conserva una [copia](backups.md) antes de reiniciar o sustituir datos.

## Inspeccionar la evidencia cercana {#inspect-the-nearest-evidence}

1. Lee el error mostrado donde ocurrió el fallo. Selecciona **Ver logs** en su estado (aparece en errores de conexión LIVE, de servidor de plugin, de cuenta y de actualización) para abrir **Diagnostics** con las entradas relacionadas. La aplicación de escritorio no tiene un elemento Diagnostics en la barra lateral: el panel se abre solo desde estas acciones y, en una ventana estrecha (menos de 768 px), se abre como una página completa que te devuelve adonde estabas. La demo interactiva sí lista Diagnostics en su barra lateral.
2. Filtra por origen, nivel o texto. Entre los orígenes útiles están LIVE, supervisión, plugins, cuenta, sincronización, actualizaciones, transporte, catálogo, instalación y colaboración.
3. Selecciona la entrada pertinente y conserva hora, código, identificadores de solicitud/entidad y descripción breve. Despliega los detalles disponibles.
4. Copia los diagnósticos filtrados o exporta el informe de texto. Si falla el portapapeles o la exportación, utiliza el texto alternativo mostrado. Revísalo antes de compartir y elimina tokens, cookies, enlaces de invitación y contenido privado.
5. Incluye una reproducción breve: página, creador/perfil/plugin seleccionado, acción, resultado esperado y resultado real. Indica si ocurrió antes o después de actualizar.

## Aislar fallos comunes {#isolate-common-failures}

Si el feed está vacío, borra búsqueda y filtros, reanuda el desplazamiento y confirma la [conexión](../live/connections.md). Pausar la vista no desconecta. Un aviso de pérdida visual no demuestra que puntos o estadísticas perdieran el mismo evento.

Si no se ejecuta una automatización, comprueba perfil activo, interruptores de evento/acción, disparador, rutas de campos y espera. Inspecciona el historial antes de modificar efectos. **Test** puede ejecutar audio, HTTP, puntos y acciones de plugins.

Para plugins, lee el error del trabajo de instalación o de conexión. Para Cloud, revisa la sesión y el área afectada en lugar de cambiar una cookie de TikTok. Para superposiciones, inspecciona pasarela y fuente. Para actualizaciones, consulta la [vía manual](../updates.md) cuando no se pueda instalar.

## Resultado esperado y estado {#expected-result-and-status}

Están disponibles filtros, copia y exportación de diagnósticos. Un paquete también requiere sus recursos web y el entorno de plataforma. En Linux, verifica GTK/WebKitGTK y una sesión X11/XWayland compatible; en Windows, WebView2. Consulta el alcance de [requisitos](../requirements.md).

## Recuperación {#recovery}

Repite después de corregir la causa concreta. Ante conflictos de revisión, carga y revisa el estado guardado actual. Si una orden remota queda sin confirmar, inspecciona su historial/estado antes de enviarla otra vez: el efecto puede haberse producido pese al tiempo de espera. Si falla el inicio, informa de paquete, versión y registro; evita borrar el directorio de datos.

<TourFrame id="diagnostics" locale="es" title="Demo de diagnostics" />

## Detalles de operación {#operational-details}

Diagnostics es un registro UI en memoria, limitado a 2.000 entradas o 2 MiB. Agrupa repeticiones dentro de cinco segundos. Muestra inicialmente 100; exportar incluye todas las entradas filtradas, mientras **Limpiar** borra el registro entero. Copia/exporta antes de cerrar, reiniciar, limpiar o cambiar/cerrar una cuenta Cloud conocida: esos cambios vacían este historial.

Si no aparece ventana, revisa `tiktools.log` nativo en `%LOCALAPPDATA%/TikTools/logs` en Windows o `${XDG_DATA_HOME:-~/.local/share}/TikTools/logs` en Linux. `TIKTOOLS_HOME` cambia la raíz y `TIKTOOLS_LOG_DIR` sustituye el directorio de logs. Si falla el propio registro, puede no existir archivo; conserva el error de terminal/inicio disponible. Los logs nativos no garantizan la redacción de la UI: revisa todo antes de compartir.

## Operaciones de línea de comandos {#command-line-operations}

Cada operación de esta guía también está disponible desde la CLI: sin conexión, scriptable y apta para agentes. Las líneas de uso son sintaxis del parser y permanecen en inglés en todos los idiomas.

<!--@include: ../../../../.generated/cli-domain-system.es.md-->

Consulta la [referencia completa de comandos](../../developer/cli.md) para las convenciones, la salida JSON y los marcadores de operaciones destructivas.
