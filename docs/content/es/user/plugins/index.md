---
title: "Instalar y administrar plugins"
docId: "user.plugins.index"
translationKey: "user.plugins.index"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "1df2c0f55bbf108c633ad923d4d6a07c14b42c079fd62b5a684138a3c415cd98"
translationRevision: "d01a3d79a9d98b5307e267780b42d4db33af5bbc1005058f109762b4388824f7"
order: 10
---

# Instalar y administrar plugins {#install-and-manage-plugins}

## Objetivo y requisitos {#goal-and-prerequisites}

Añade una integración, revisa el acceso solicitado y confirma que sus acciones funcionan. Necesitas un paquete de escritorio compatible con el sistema operativo, arquitectura y versión del host exigidos por el plugin. El catálogo remoto y las descargas requieren Internet; algunos servicios también necesitan [sesión de Cloud](../cloud/account.md).

## Revisar antes de activar {#review-before-enabling}

1. Abre **Plugins** y consulta Installed, Explore o Updates. Explore solicita únicamente plugins. Las plantillas y perfiles se encuentran en [Automations](../automations/templates.md).
2. Selecciona un plugin para revisar descripción, versión, compatibilidad y entorno de ejecución. Comprueba editor, capacidades y permisos; el nombre visible por sí solo no demuestra confianza.
3. Usa el flujo de instalación para inspeccionar la vista previa del paquete. Revisa versión exacta, información de firma, acceso solicitado y diferencias respecto a la versión instalada antes de confirmar.
4. Espera el resultado del trabajo de instalación. Descargar, instalar y activar son etapas distintas; una tarjeta del catálogo no significa que el plugin esté preparado.
5. Abre sus paneles Settings o Connection. Introduce dirección y credenciales únicamente en los campos previstos. Usa la comprobación de conexión declarada si existe.
6. Activa el plugin y comprueba si aparecen sus acciones o páginas. Crea una [regla de registro](../automations/first-rule.md) limitada antes de vincular una acción externa potente.

Los plugins pueden ejecutar código nativo o procesos separados. Un proceso puede aislar un fallo, pero no constituye una zona aislada del sistema operativo. Instala software de editores confiables. Una firma válida identifica la procedencia del paquete revisado; no garantiza que todos sus efectos sean apropiados para tu flujo.

## Elegir cómo se actualizan los plugins {#choose-how-plugins-update}

El comportamiento de las actualizaciones tiene dos niveles. Para todos los plugins, abre **Plugins**, luego el menú de herramientas del catálogo y **Preferencias**:

- **Canal** selecciona versiones **Estable** o **Beta**.
- **Actualizaciones automáticas** es una de estas opciones: **No comprobar**, **Avisarme**, **Instalar correcciones automáticamente** o **Instalar correcciones y novedades automáticamente**.
- **Comprobar cada** fija el intervalo, de 1 a 168 horas.
- **Permitir instalar paquetes locales** permite instalar un archivo `.plugin` desde el disco.

Para cambiar los valores de un plugin instalado desde un registro, abre sus detalles, ve a **Versiones** y cambia su propio canal y su ajuste de actualización automática, o selecciona **Mantener esta versión (fijar)** para que no avance. Los mismos controles existen como `tiktools plugin policy`, `plugin pin` y `plugin unpin`. Una actualización que pide permisos nuevos o una versión mayor nueva siempre espera tu revisión, sea cual sea el ajuste.

## Conexiones de servidor y webhooks de Cloud {#server-connections-and-cloud-webhooks}

Los plugins que hablan con un servicio externo guardan su dirección y credenciales en el panel **Conexiones de servidor** de **Connections**. Selecciona un servidor para editar sus ajustes y ejecutar su prueba de conexión.

Cuando el host anuncia las integraciones de Cloud, aparece un área **Webhooks** junto a **Servidores**. Permite que un servicio externo envíe eventos a tu cuenta:

1. Escribe un nombre de conexión de 1 a 120 caracteres y selecciona **Crear webhook**.
2. Copia ahora la dirección de entrega y el secreto de firma. El secreto se muestra una sola vez: usa **Copiar secreto**, guárdalo donde el servicio externo guarda sus secretos de firma y selecciona **Listo**.
3. Cada conexión indica si está **Activa** o **Revocada**. **Eventos** lista las entregas recientes que recibió y **Desconectar** (seguido de **Confirmar desconexión**) la revoca.

Los webhooks requieren [iniciar sesión en Cloud](../cloud/account.md) y son independientes de los ajustes de servidor de los plugins y de tu conexión con TikTok.

## Plugins que puedes encontrar {#plugins-you-may-find}

Estos plugins opcionales se publican en el repositorio de plugins independiente. Lo que Explore ofrece realmente depende del registro que uses, así que comprueba antes la versión y el acceso solicitado.

| Plugin | Qué hace | Notas de configuración |
| --- | --- | --- |
| Hotkeys (`hotkeys`) | Publica eventos de atajos globales y secuencias de teclas (`hotkey.pressed`) que las automatizaciones pueden usar como disparador, e informa del estado del oyente como `hotkey.status`. | Solo escritorio. Usa un complemento nativo, así que revisa su nivel de confianza antes de activarlo. |
| Minecraft Server (`minecraft.server`) | Controla un servidor local de Minecraft mediante el mod CommandAPI: dar objetos, generar mobs, aplicar efectos, cambiar el clima, enviar mensajes y ejecutar comandos. | Define la **Server URL**; su puerto cambia en cada inicio de Minecraft salvo que lo fijes en el juego. No hay sonda de conexión, así que usa una prueba de acción. |
| PEAK Game (`peak.game`) | Controla PEAK mediante su PEAKapi local: genera objetos, entidades y peligros, y elimina lo que creó la API. | Inicia PEAK una vez con BepInEx y PEAKapi, y luego usa **Connect automatically** en su página de conexión para importar el token. |
| R.E.P.O. Game (`repo.game`) | Controla R.E.P.O. mediante su API REST local: genera enemigos, objetos, valiosos y mejoras, cura o revive a un jugador y elimina los enemigos generados por la API. | Inicia R.E.P.O. una vez con REPOapi y luego usa **Connect automatically** en su página de conexión. |
| Sonora (`sonora`) | Controla un reproductor Sonora en ejecución: buscar y reproducir, buscar y poner en cola, reproducir, pausar, siguiente y anterior. | Deja vacía la ruta del socket para usar el socket de control predeterminado del reproductor. |
| Text Intelligence (`textintel`) | Procesador previo al filtrado que analiza los comentarios del chat y los nombres de los espectadores con un motor local antes de que se ejecuten los filtros de automatización. Las anotaciones aparecen en `event.intel` y los campos originales nunca cambian. | Elige qué analizar en sus ajustes. Si el análisis falla, el evento original pasa sin cambios. |

## Resultado esperado y estado {#expected-result-and-status}

Están disponibles la revisión de paquetes, los trabajos de instalación, las preferencias y la gestión de versiones. Las acciones concretas dependen del manifiesto instalado, las capacidades del host y el servicio externo. Los procesadores de eventos tienen un panel propio y pueden añadir campos de análisis opcionales; los campos originales siguen siendo distintos.

## Recuperación {#recovery}

Ante un fallo, lee el error del trabajo para identificar incompatibilidad, firma, entorno o descarga. Evita debilitar la verificación para eliminar un aviso. Si una actualización falla, revisa las versiones conservadas y usa la reversión cuando esté disponible. Comprueba automatizaciones dependientes antes de desactivar o desinstalar. Conserva [copias](../preferences/backups.md) de datos y configuración antes de eliminarlos.

<TourFrame id="plugin" locale="es" title="Demo de plugins" />

## Operaciones de línea de comandos {#command-line-operations}

Cada operación de esta guía también está disponible desde la CLI: sin conexión, scriptable y apta para agentes. Las líneas de uso son sintaxis del parser y permanecen en inglés en todos los idiomas.

<!--@include: ../../../../.generated/cli-domain-plugin.es.md-->

<!--@include: ../../../../.generated/cli-domain-registry.es.md-->

<!--@include: ../../../../.generated/cli-domain-processor.es.md-->

Consulta la [referencia completa de comandos](../../developer/cli.md) para las convenciones, la salida JSON y los marcadores de operaciones destructivas.

<TourFrame id="pluginSetup" locale="es" title="Guía interactiva: Configurar un plugin" />
