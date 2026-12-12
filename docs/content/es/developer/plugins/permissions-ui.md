---
title: "Permisos e interfaz aislada de plugins"
docId: "developer.plugins.permissions-ui"
translationKey: "developer.plugins.permissions-ui"
locale: "es"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "23053eca12109a6827e3483d3025ee8fba955eb548f9c04b654a30699999e918"
translationRevision: "eac7e9eacc6aaa99bb2e11f509f9c45f26d2bf6181fa91b772934da57cb6c3c9"
order: 270
---

# Permisos e interfaz aislada de plugins {#plugin-permissions-and-isolated-ui}

## Objetivo y requisitos {#goal-and-prerequisites}

Expón configuración y efectos intencionales sin importar scripts de plugins a la aplicación principal. Usa manifiesto validado, paquetes SDK/UI compatibles y host privado. Lee [confianza del runtime](runtimes.md): una capacidad declarada no aísla del sistema a bibliotecas nativas ni procesos.

## Declarar una contribución mínima {#declare-a-narrow-contribution}

Describe campos de acciones/ajustes mediante esquemas JSON e indicaciones de interfaz. Las páginas declarativas sencillas renderizan componentes confiables del host. `events.publish` permite intenciones de evento; audio exige capacidad `audio.play` y permiso `audio.output`. Consulta el [esquema canónico](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-sdk/plugin.schema.json) y el analizador Rust, evitando copiar una lista exhaustiva de permisos.

Las páginas declarativas pueden incluir `recipes.css`; el instalador compila esas reglas con el mismo pipeline de utilidades y limita cada selector al subárbol de la página. Los nodos son datos y no tienen atributo `class`: asigne una `key` estable al nodo y apunte al identificador renderizado `[data-plugin-node="key"]`, componiendo utilidades con `@apply`. Como esta hoja entra en el documento privilegiado del host, las cargas externas y el CSS global del documento como `@keyframes`, `@font-face`, `@property` y `@layer` se rechazan en lugar de ejecutarse.

Los procesadores requieren su contribución de enriquecimiento y devuelven anotaciones/vistas/registros sin efectos. Los observadores necesitan `events.subscribe` y reciben sobres estables mediante entrega acotada, sin acceder al enum interno Rust ni a manejadores arbitrarios de transporte.

## Construir una página aislada {#build-an-isolated-custom-page}

Un manifiesto `ui` con `apiVersion:1` y `mode:"webview"` apunta a una entrada HTML confinada dentro de `ui/`. La plantilla `webview-ui` usa componentes Vue de un solo archivo compilados durante la instalación, sin compilación JavaScript. La aplicación aloja un marco de origen opaco con scripts; las ventanas separadas opcionales utilizan un intermediario nativo restringido. El código personalizado nunca ejecuta dentro del runtime Vue principal.

Los componentes de un solo archivo pueden importar ayudantes `.js` y `.ts` relativos dentro de `ui/`. El instalador copia los ayudantes accesibles en `__tiktools/sfc/`, elimina los tipos TypeScript con el mismo compilador y reescribe importaciones estáticas, reexportaciones e importaciones dinámicas. Se resuelven archivos sin extensión y módulos `index`; un especificador `.js` explícito también puede nombrar un archivo `.ts` hermano cuando no existe el `.js`. Solo los módulos propios aprobados `@tiktools/plugin-ui`, `/tour`, `/icons`, `/kit`, `/guides` y `/jsx-runtime` se resuelven como imports de paquetes. El código de renderizado TypeScript JSX/TSX se convierte en llamadas del runtime de Vue durante la instalación. Otros imports de paquetes, imports de recursos, sufijos de consulta/fragmento y archivos fuera de `ui/` quedan fuera del contrato sin build: un componente que los referencia se omite con una advertencia de instalación en lugar de guardarse como una página rota.

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
window.addEventListener('pagehide', stop, { once: true });
```

El host proporciona la identidad; el cliente no puede elegir otro plugin. El intermediario limita ajustes, acciones, opciones y eventos al plugin propio, además de idioma/tema. Una página sin intermediario falla explícitamente. Ejecutar una acción tiene efectos reales aunque el botón indique prueba.

## Resultado esperado y estado {#expected-result-and-status}

Renderizado declarativo, marcos y ventanas nativas tienen contratos y pruebas implementados. CORS/CSP, vínculo de ventana e intermediario nativo mantienen juntos el límite; Shadow DOM no lo hace. No es necesario borrar el IPC no configurable de WebKitGTK porque su controlador ya está restringido.

## Recuperación y verificación {#recover-and-verify}

Ante un marco vacío, revisa rutas, CSP y CORS de origen opaco antes de relajar políticas. Ante intermediario ausente, revisa el contexto anfitrión. Ejecuta `bun scripts/task.ts test bun plugin-ui` y las pruebas frontend correspondientes. El [paquete del intermediario](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-ui/src/broker.ts) define versiones, sobres y liberación.

## Detalles de operación {#operational-details}

Los procesadores de evidencia necesitan `processorTypes` y capacidad `events.enrich`; los procesadores de decisión usan `stage: "decision"` y la capacidad `events.decide`. Se omiten paquetes declarativos porque no ejecutan código de procesador. Instala/habilita el paquete y comprueba su estado antes de probar una muestra. Parte del manifiesto TextIntel y `Plugin::enrich` del SDK, no de un manifiesto solo declarativo. Véase [la receta operativa](../automations.md#operational-details).

Las llamadas con promesa fallan sin broker, pero `subscribe` en página superior devuelve una función vacía y se ignoran errores de suscripción iframe. Comprueba `broker.transport()` y una llamada como `getSettings()`, mostrando su rechazo; suscribirse no prueba conexión. Verifica aislamiento con el comando exacto siguiente.

```sh
bun scripts/task.ts test web plugin-webview-host
```

```ts
const broker = createBrokerClient();
console.log(broker.transport());
await broker.getSettings();
```

```json
{"capabilities":["events.enrich"],"processorTypes":[{"id":"acme.analyze","title":{"default":"Analyze"},"eventTypes":["tiktok.chat"],"stage":"evidence","timeoutMs":250,"failureMode":"pass-through","inputs":[{"path":"event.data.comment","role":"message"}]}]}
```
