---
title: "Primera conexión LIVE"
docId: "user.start.first-live"
translationKey: "user.start.first-live"
locale: "es"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "fff247a8ec59baa1ebf6f4ad0019f456f1f48cfdd95ab624007bda0f7f208c96"
translationRevision: "80a5b96c9714fca835643daf55e5a103e8049dad8816dbdcc878b005c4dca9f4"
order: 30
---

# Primera conexión LIVE {#first-live-connection}

## Objetivo y requisitos {#goal-and-prerequisites}

Conecta a un creador, recibe un evento e inspecciona sus detalles antes de activar automatizaciones. Para un LIVE real necesitas una instalación de escritorio funcional, acceso a internet y un creador que esté transmitiendo en ese momento.

<DocCallout title="Practica antes de tu transmisión" tone="tip">

Los ejemplos siguientes usan los controles reales con datos ficticios. Puedes conectar `demo_creator` sin una cuenta de TikTok. Que la demo funcione no valida una sesión real de TikTok. Iniciar sesión en Cloud es una conexión distinta y no autentica TikTok.

</DocCallout>

## Conectar {#connect}

<DocSteps>

1. **Elige el creador.** Abre **Conexiones** o usa **Conectar** en la barra de estado inferior. Introduce el identificador del creador; el `@` inicial es opcional. Usa el identificador, no el nombre visible.
2. **Elige las opciones de conexión.** Deja **Usar una cookie de sesión** apagado cuando el acceso como invitado sea posible. Si la sala requiere tu sesión autorizada, activa el control e introduce la cookie solo en su campo enmascarado. Deja **Vigilar y conectar automáticamente** desactivado en esta primera conexión directa.
3. **Establece la conexión.** Pulsa **Conectar** y espera a que se estabilice el estado. Prueba el panel siguiente con `demo_creator` y observa el indicador de conexión.

</DocSteps>

<DemoFrame scenario="connection" locale="es" panel="connection" title="Practica tu primera conexión LIVE" />

## Resultado esperado {#expected-result}

El estado cambia a conectado. Abre **Feed en vivo** y espera un evento o pide un mensaje de chat inocuo. Comprueba el creador y la hora y selecciona el evento para inspeccionar sus detalles. Selecciona el nombre o el avatar de un espectador para inspeccionar su perfil registrado.

<DemoFrame scenario="feed" locale="es" panel="feed" title="Reconoce los primeros eventos en el feed" />

Una sala inactiva puede legítimamente no producir eventos nuevos. Los puntos dependen de las reglas de puntos habilitadas y los resultados de automatización, de las acciones y eventos configurados. Recibir un evento es la primera comprobación; no activa esas funciones automáticamente.

## Monitoreo y reconexión {#monitoring-and-reconnecting}

Tras una conexión directa correcta, **Vigilar y conectar automáticamente** puede esperar a que el creador inicie su LIVE. Su estado distingue espera, comprobación y actividad de conexión. Detén el monitor para editar un campo de creador bloqueado. Reconectar al mismo creador conserva el feed actual; cambiar de creador inicia otro contexto de feed.

## Recuperación {#recovery}

Si el creador está desconectado, confirma que la sala está en directo antes de reintentar. Ante errores de autenticación o de límite de solicitudes, revisa **Diagnostics** y sigue la condición de reintento indicada; repetir clics no repara una sesión caducada en el servicio.

<DocCallout title="Mantén privadas las cookies de sesión" tone="warning">

Si necesitas una cookie, obtén una sesión autorizada reciente y mantén su valor fuera de capturas, registros y solicitudes de soporte. Permanece en memoria y no es una credencial reutilizable de Cloud. Desconecta antes de probar otro creador.

</DocCallout>
