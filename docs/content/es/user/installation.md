---
title: "Instalar en Windows o Linux"
docId: "user.start.installation"
translationKey: "user.start.installation"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "19d14a5e483ba63a791e63993623bd370d97160d0cd704e6547f6c765b204df9"
translationRevision: "686831e5cb8ca1db6c6360e5b915bafac85f360e4033029500bf1a7932feb179"
order: 20
---

# Instalar en Windows o Linux {#install-windows-or-linux}

## Objetivo y requisitos {#goal-and-prerequisites}

Instala un paquete de escritorio publicado sin preparar un compilador. Descarga desde las [versiones de GitHub](https://github.com/RemakeLive/TikTools-app/releases) del proyecto y sigue las instrucciones de tu sistema operativo.

<DocRequirements title="Antes de empezar">

- Revisa los [requisitos del sistema](requirements.md) y elige un paquete compatible con tu equipo.
- Cierra cualquier instancia abierta de TikTools antes de sustituir la aplicación.
- Lee las notas de la versión y conserva su `SHA256SUMS.txt` para verificar la descarga.
- Antes de probar otra versión, respalda el directorio de datos con la aplicación detenida.

</DocRequirements>

## Elige un paquete {#choose-a-package}

<DocTabs label="Elige tu sistema">

<template #windows>

Elige el **`installer.exe`** x86_64 para una instalación NSIS por usuario. La aplicación de escritorio requiere **WebView2**; instálalo si el instalador lo solicita.

Usa el paquete **ZIP** para un directorio portátil. Extrae el archivo completo y conserva juntos el ejecutable, `web/` y el resto de los recursos empaquetados.

[Instrucciones para Windows](#windows)

</template>

<template #linux>

Elige **`installer.AppImage`** para una imagen ejecutable portátil en un escritorio Linux compatible, **`installer.deb`** para instalar mediante un gestor de paquetes Debian/Ubuntu, o **TAR.GZ** para un directorio portátil con el ejecutable y sus recursos.

AppImage necesita permiso de ejecución. DEB usa tu gestor de paquetes para resolver las dependencias de ejecución. Extrae el directorio TAR.GZ completo y conserva juntos todos los recursos empaquetados.

[Instrucciones para Linux](#linux)

</template>

</DocTabs>

Comprueba si la versión es estable o preliminar. Los prereleases son candidatos de depuración, no una garantía automática de compatibilidad en producción. Usa el `SHA256SUMS.txt` de la versión para comprobar los bytes descargados antes de sustituir una instalación existente.

## Windows {#windows}

<DocSteps>

1. Descarga el instalador x86_64 y verifica su checksum.
2. Ejecuta el instalador con la cuenta de usuario que utilizará TikTools. Instala WebView2 si se solicita.
3. Abre TikTools. Entra en **Ajustes → General** para elegir el idioma de la interfaz.
4. Si usas un ZIP portátil, extrae todo el directorio. Conserva `web/` y los demás recursos empaquetados junto al ejecutable; no ejecutes un EXE copiado por separado.

</DocSteps>

## Linux {#linux}

<DocSteps>

1. Descarga el AppImage, DEB o archivo portátil correspondiente y verifica su checksum.
2. Para AppImage, permite su ejecución desde el gestor de archivos o aplica `chmod +x` al archivo descargado y ábrelo.
3. Para DEB, instálalo con el gestor de paquetes del sistema para que se resuelvan sus dependencias de ejecución.
4. Para TAR.GZ, extrae el directorio completo y ejecuta su ejecutable de escritorio con los recursos empaquetados intactos.

</DocSteps>

## Resultado esperado {#expected-result}

TikTools abre sin conexión. Los datos se guardan aparte de la instalación, normalmente en `%LOCALAPPDATA%/TikTools` en Windows o `~/.local/share/TikTools` en Linux.

## Recuperación {#recovery}

Si el paquete falla antes de mostrar una ventana, revisa los diagnósticos y los errores de bibliotecas ausentes antes de modificar cuentas o migraciones. Antes de probar otra versión, respalda el directorio de datos con la aplicación detenida. Reinstalar un ejecutable antiguo no revierte migraciones de la base de datos. Continúa con el [primer LIVE](first-live.md) o las [actualizaciones](updates.md).

## Detalles de operación {#operational-details}

Si la ventana no llega a abrirse, usa el log nativo `tiktools.log`: Windows `%LOCALAPPDATA%/TikTools/logs`, Linux `${XDG_DATA_HOME:-~/.local/share}/TikTools/logs`, salvo que `TIKTOOLS_HOME` o `TIKTOOLS_LOG_DIR` cambien la ubicación. La inicialización del registro puede fallar antes de que exista un archivo. Conserva el error de terminal disponible y revisa [retención y privacidad de diagnósticos](preferences/troubleshooting.md#operational-details) antes de compartir.
