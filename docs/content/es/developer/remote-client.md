---
title: "Clientes remotos y recuperación"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: "es"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "bf7ec29cb7f2d62e4f376ffa5ed22c815258937b6ccd34a4804a491803078f41"
translationRevision: "64f2e95a5a033c191cbdb2d3ed4d681297304aa21c4368b982c51b0ff59ad251"
order: 90
---

# Clientes remotos y recuperación {#remote-clients-and-recovery}

## Objetivo y requisitos {#goal-and-prerequisites}

Controla un host desde otro dispositivo sin crear un núcleo LIVE local. El control remoto no está compilado en el host ni en la CLI: es el plugin instalable `tiktools.remote-control`, que posee su relay WSS y llega al host solo por el canal `host.call`, restringido por capacidades. Necesitas iniciar sesión en Cloud en el host, el plugin instalado y activado, y una invitación de equipo aprobada por el propietario (consulta [colaboración](collaboration.md) para los permisos y [transportes](transports.md) para las demás rutas).

Ya no existen las órdenes `tiktools remote inspect|pair`, las opciones `--remote-profile` y `--fingerprint`, los archivos de perfil, la característica `remote-profiles` del SDK ni el ayudante `RecoveryStream`. `tiktools-desktop --controller` y `--remote-profile` se rechazan al iniciar con un mensaje que remite al plugin.

## Iniciar la pasarela del plugin {#start-the-plugin-gateway}

La implementación de referencia es [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote). Es un ejemplo, no un plugin empaquetado: el paquete de producción se construye desde el repositorio externo de plugins. Su manifiesto aporta cuatro acciones, y la CLI puede ejecutarlas cuando el plugin está instalado e iniciado:

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` comprueba el canal con el host, `start` abre el relay para un host y un dispositivo emparejados, `stop` lo cierra y `status` indica `running` o `stopped`. Las mismas acciones son botones en la página **Remote Control** del plugin. Sustituye `HOST_ID` y `DEVICE_ID` por los identificadores que ves tras registrar el host y el controlador.

## Cómo se autentica el ejemplo {#how-the-example-authenticates}

El plugin nunca recibe un token de portador, un manejador `ControlApi`, cookies ni ajustes sin procesar. Pide dos cosas al host mediante `host.call`:

1. `cloud.status` devuelve el origen de Cloud, que no es secreto.
2. `remote.controller.ticket` devuelve un ticket de relay de vida corta y un solo uso, que el host emite con su propia sesión de Cloud.

Con eso abre `/api/v3/remote/socket`, envía el ticket, espera una trama `ready` con el rol `controller` y reenvía cada trama `command` admitida a `remote.command.dispatch`. El host controla la caducidad, la revisión de política y la identidad, así que un plugin no puede falsificar la autorización de un controlador. Solo se despacha una lista cerrada de operaciones de lectura (estado de LIVE, lecturas de workflows, automatizaciones y competiciones, e información y clasificación de puntos); cualquier otra se rechaza. El emparejamiento y los permisos se gestionan con `remote.pair.list`, `remote.grant.list` y `remote.grant.revoke`. Una conexión de relay solo prueba el transporte, nunca autoridad RPC.

## Conservar la identidad de las órdenes {#preserve-command-identity}

Lee el recurso con metadatos antes de una mutación admitida. Conserva revisión base, instancia del host e identificador duradero. Si la conexión se corta tras enviarla, consulta `collaboration.commands.get` con ese mismo identificador. Un recibo es histórico: actualiza el recurso aparte. Deshabilitar/borrar workflows, ajustar puntos y enviar borradores desactivados tienen contratos y permisos diferentes.

## Resultado esperado y estado {#expected-result-and-status}

El control remoto es experimental. Iniciar el relay, completar el emparejamiento o tener un enlace listo no autoriza ediciones arbitrarias: el plugin recibe una sesión nueva, estrecha y de duración limitada en cada llamada. Las lecturas remotas de automatizaciones exponen resúmenes cerrados, nunca código editable; activar/disparar de forma remota y la adopción por el propietario local siguen siendo cosas separadas. El escritorio no tiene en esta compilación ventana de controlador ni diario vinculado a un perfil.

## Recuperación {#recover}

Ante un hueco de secuencia, usa la ruta negociada de instantánea/reanudación de la suscripción y borra las proyecciones privadas si cambia la identidad. No repitas automáticamente mutaciones de negocio tras reconectar. Si el socket del relay se cierra, el plugin registra el motivo y conserva su entorno hasta que ejecutes `stop`; ejecuta `stop` y luego `start` de nuevo, lo que solicita un ticket nuevo. La aceptación real entre varios equipos debe informarse aparte de las pruebas en loopback.

## Detalles de operación {#operational-details}

Aplica cada evento fiable a la instantánea/proyección correspondiente antes de `acknowledge`; confirmar antes pierde evidencia de recuperación. Reconecta/reanuda solo con la misma instancia, suscripción, sesión y permiso. Un hueco, contexto cambiado, cursor rechazado o cierre del navegador por gap requiere instantáneas autorizadas nuevas y otra suscripción. No repitas mutaciones desde el historial. Usa la [receta de metadatos/ID original](control-api.md#operational-details) para escrituras inciertas.

El `event` local contiene `{topic,data?}`; variantes unitarias pueden omitir datos. En remoto `event.params` es ReliableEvent, con secuencia de texto, ID, versión de recurso y actor. `event.gap` es otro método. Los sobres siguientes son ilustrativos, no replay durable de efectos perdidos.

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## Operaciones de línea de comandos {#command-line-operations}

Cada operación de esta guía también está disponible desde la CLI: sin conexión, scriptable y apta para agentes. Las líneas de uso son sintaxis del parser y permanecen en inglés en todos los idiomas.

<!--@include: ../../../.generated/cli-domain-web.es.md-->

Consulta la [referencia completa de comandos](cli.md) para las convenciones, la salida JSON y los marcadores de operaciones destructivas.
