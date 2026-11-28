---
title: "Iniciar sesión en tu cuenta de Cloud"
docId: "user.cloud.account"
translationKey: "user.cloud.account"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "287187cd5b4cfe9b54a32b812529b8ab726900984bb6f56b198dab3bfa369c09"
translationRevision: "cd38c67bcfa4fc834544afdb9231c34b689b6b0e4c39099315191a53d3ddd438"
order: 10
---

# Iniciar sesión en tu cuenta de Cloud {#sign-in-to-your-cloud-account}

## Objetivo y requisitos {#goal-and-prerequisites}

Conecta la aplicación de escritorio a su servicio Cloud configurado para operaciones de catálogo y colaboración vinculadas a una cuenta. Necesitas Internet, un navegador del sistema y un almacén de credenciales del sistema operativo funcional. La edición local sigue siendo útil sin Cloud; su sesión no autentica la conexión LIVE de TikTok.

## Iniciar y verificar la identidad {#sign-in-and-verify-identity}

1. Abre **Settings → Account**. Lee el estado actual antes de iniciar otro acceso.
2. Pulsa **Sign in**. El escritorio inicia un receptor de retorno local y abre la página de acceso configurada en el navegador del sistema.
3. Completa el acceso del servicio y vuelve a TikTools. Si no se abrió el navegador, utiliza la URL mostrada para ese intento. Trátala como privada y no la publiques.
4. Espera a que el estado indique sesión iniciada. Confirma nombre o correo antes de abrir un catálogo privado o equipo.
5. Despliega los diagnósticos de Account si aparece un error. Usa **Cancel** para abandonar un intento pendiente en lugar de mantener varios activos.
6. Al terminar en un equipo compartido, pulsa **Sign out** y verifica el cambio de estado.

El host nativo administra el token de sesión. Guarda las credenciales mediante el almacén del sistema operativo y solo entrega estado no secreto a la interfaz. No existe una alternativa de archivo en texto plano si falla el almacenamiento seguro. Copiar la carpeta de datos no transporta una sesión autenticada.

## Copia de seguridad en tu cuenta {#back-up-to-your-account}

Con la sesión iniciada, **Settings → Account** muestra el panel **Copia de seguridad y restauración**. Guarda tus reglas, perfiles, ajustes y archivos en la nube en tu cuenta para restaurarlos en otro dispositivo, y tiene dos pestañas: **En la nube** y **En este PC**.

1. En **En la nube**, conserva el nombre sugerido o escribe uno propio y selecciona **Guardar en la nube**. La copia aparece en la lista con su fecha, tamaño y contenido.
2. Para guardar una copia en este PC, abre **En este PC** y selecciona **Exportar archivo**, que descarga tus datos actuales de la nube como un archivo `.json`. **Elegir archivo…** carga uno de esos archivos, muestra su contenido y te permite **Guardar en mi cuenta** con un nombre o restaurarlo directamente.
3. Cada copia guardada se puede descargar, restaurar o eliminar. **Restaurar copia** muestra primero cuántos registros, documentos y archivos importará, y nada cambia hasta que confirmes con **Restaurar ahora**. Eliminar pide confirmación y no se puede deshacer.
4. Revisa los medidores de **Plan y almacenamiento** (Espacio de trabajo, Recursos, Overlays y Copias). Cada uno compara un número de elementos y el espacio usado con los límites de tu plan. Cuando el número de copias alcanza su límite, no puedes guardar más hasta eliminar una.

Una copia nunca contiene secretos, cookies ni el historial local del feed. No sustituye la copia con la aplicación cerrada descrita en [Respaldar y restaurar el trabajo local](../preferences/backups.md).

## Resultado esperado y estado {#expected-result-and-status}

El acceso nativo, la restauración y el cierre de sesión están disponibles en hosts compilados con autenticación Cloud. Una cuenta configurada puede restaurarse al reiniciar y validarse de nuevo con el servicio. Introducir otra cookie de TikTok no repara un host sin Cloud o sin configuración.

La disponibilidad del acceso y la aceptación real de proveedores y plataformas dependen del servicio desplegado y del equipo. Una validación local no demuestra que funcionen todas las rutas de producción.

## Recuperación {#recovery}

Si el intento caducó o se canceló, ciérralo e inicia uno nuevo. Ante fallos de red o servicio, conserva el código de diagnóstico y repite tras recuperarse. Si falla el almacén de credenciales, restablece el almacenamiento seguro del sistema; no pegues tokens en ajustes ni en mensajes de soporte. Consulta [Changes](changes.md) para sincronización explícita y [colaboración](collaboration.md) para los permisos separados.

## Detalles de operación {#operational-details}

Cerrar sesión elimina credenciales locales y limpia el contexto antes de intentar revocación remota de mejor esfuerzo. La UI sin sesión confirma retirada local, no revocación remota durante fallo de red. Usa administración de sesiones del servicio si existe. Exporta Diagnostics antes de cerrar/cambiar cuenta conocida: se limpia ese historial UI. Cookies TikTok y sesiones de host remoto son identidades separadas.

## Operaciones de línea de comandos {#command-line-operations}

Cada operación de esta guía también está disponible desde la CLI: sin conexión, scriptable y apta para agentes. Las líneas de uso son sintaxis del parser y permanecen en inglés en todos los idiomas.

<!--@include: ../../../../.generated/cli-domain-cloud.es.md-->

Consulta la [referencia completa de comandos](../../developer/cli.md) para las convenciones, la salida JSON y los marcadores de operaciones destructivas.
