---
title: "Arquitectura y límites de la demo web"
docId: "developer.demo"
translationKey: "developer.demo"
locale: "es"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "f90de71b607d3606d779d9b812a1c0431d8356aa328ddd2cbd573098764f13dc"
translationRevision: "bf4a55050cc7349c56e7c1d37340aab2e6b2b13606d0739f357f42a08702bba4"
order: 140
---

# Arquitectura y límites de la demo web {#browser-demo-architecture-and-limits}

## Objetivo y requisitos {#goal-and-prerequisites}

Explora la interfaz real de la aplicación con datos sintéticos en un navegador. Usa Bun 1.4.4 y la instalación bloqueada del repositorio. La entrada explícita de la demo funciona sin Rust, cuentas ni host activo. Su runtime y las pruebas de aceptación en navegador forman parte del repositorio.

## Compilar e inspeccionar {#build-and-inspect}

```sh
bun scripts/task.ts docs check
bun scripts/task.ts demo dev
bun scripts/task.ts demo build
bun scripts/task.ts site build
bun scripts/task.ts site preview
```

Para previsualizar cambios sin commit usa `TIKTOOLS_SITE_ALLOW_DIRTY=1 bun scripts/task.ts site build`. Su manifiesto se marca como dirty y la publicación lo rechaza. El ensamblado final exige que ambos paquetes informen el mismo SHA Git limpio y la misma base; vuelve a compilar después del commit. Inicia un servidor de desarrollo o de previsualización únicamente cuando quieras trabajar en el navegador local. `docs` posee VitePress y `demo` el paquete web de la aplicación; `site build` los reúne en un único sitio estático. El workspace documental conserva su dependencia VitePress separada de la cadena de herramientas Vite 8 de la aplicación. Las órdenes no deben instalar dependencias silenciosamente ni invocar Cargo.

## Conservar el límite de aplicación {#preserve-the-application-boundary}

`src/web/app/mount-workspace.ts` proporciona la factoría compartida de aplicación/Pinia/router; importarla no monta nada ni elige un transporte. El arranque explícito de la demo aporta `src/web/demo/runtime/transport.ts` en el límite compartido `ControlTransport`/cliente de control. Las muestras puras viven en `demo/fixtures/base-host.ts`, independientes de Playwright. `shared/lib/app-storage.ts` y `demo/storage.ts` ofrecen adaptadores de almacenamiento aislados para que un reinicio no borre preferencias nativas ni otra instancia de la demo. Páginas, widgets y funcionalidades deben usar sus stores de entidad y las llamadas existentes de `src/web/shared/api`. No crees una segunda aplicación de imitación, no inyectes APIs nativas falsas en el arranque nativo normal ni dejes que una solicitud de la demo llegue a un host real.

`demo/scenarios.ts` valida 11 identificadores de escenario y las rutas, idiomas y recorridos permitidos. Los ejemplos enfocados admiten además `embed=connection|feed|automation|points|overlays`. Cada panel incrustado exige su ruta correspondiente y no puede iniciar un recorrido; las combinaciones no válidas fallan en la validación. La entrada enfocada omite la navegación del workspace y conserva las páginas, stores y runtime simulado reales. Todo iframe de documentación fija además `framed=1`, que oculta la barra grande `DemoToolbar` dentro del marco. Los controles compactos Reproducir/Pausar, Siguiente evento y Reiniciar viven en el `DemoFrame` padre; las demos independientes conservan su barra completa. `runtime/host.ts` registra handlers explícitos de métodos; discovery lista esos handlers, los IDs de solicitud se devuelven en `rpc-response` y los efectos no admitidos devuelven un error de inmediato. El host prepara registros ficticios y avanza un reloj fijo un paso por cada Siguiente evento. Reproducir y Siguiente evento conectan primero al creador ficticio mediante el RPC simulado si hace falta y luego entregan un evento inmediato. Reproducir continúa cada dos segundos; Pausar detiene la producción. El estado de reproducción y el contador de eventos aparecen en la barra independiente o en los controles compactos del padre en los marcos de documentación. El flujo termina a los 300 pasos y conserva como máximo 60 eventos del feed y 60 ejecuciones. Las colas de respuestas y los registros almacenados tienen límites independientes. Conectarse desde la página Connections no sale de ella por defecto; el enlace destacado al feed es la guía. El interruptor opcional está en la página Connections y se guarda por instancia de demo; viene desactivado por defecto.

Los controles de la documentación se comunican con el iframe mediante un puente de mensajes acotado que comprueba el origen del mensaje, la ventana emisora y el identificador de instancia. Solo acepta comandos de reproducción, reinicio y recuperación de conexión predefinidos; no expone llamadas RPC arbitrarias.

Reiniciar limpia únicamente el prefijo `tiktools.demo.<instance>.*` y recarga el marco. Recargar reinicia los singletons de módulo, journals, i18n y diagnósticos. Los distintos marcos incrustados reciben identificadores de instancia distintos. Al salir de la página se desmonta Vue, se liberan los stores, se desconectan cliente y transporte y se detienen ambos temporizadores. La demo no instala un puente `window.ipc` ni realiza HTTP arbitrario, shell, RCON, ejecución de scripts de visitantes ni instalación nativa de actualizaciones. Su CSP rechaza conexiones de red. Las plantillas de log y la simulación de filtros usan funciones puras compartidas; son ejemplos del contrato del frontend, no un sustituto de la ejecución en Rust.

La entrada compartida `startTour(id, {router, capabilities, taskState})` y el registro exportado `tourRegistry` están en `src/web/features/guided-help/index.ts`. Veinte recorridos versionados utilizan objetivos estables de página y catálogos separados para cada idioma admitido. Cargan Driver.js solo bajo demanda, limitan los objetivos al workspace, respetan el movimiento reducido, restauran el foco y cancelan las esperas acotadas al navegar. Cerrar una guía nunca completa una tarea ni ejecuta una acción de la aplicación; los recorridos informativos solo se completan al terminar su último paso, mientras que los recorridos de acción siguen exigiendo un estado verificado del host. El selector de tutoriales nombra la tarea completa, prepara su escenario y pausa la reproducción antes de iniciar. El control de cierre de Driver descarta la guía y la barra informa del resultado. Reiniciar limpia el progreso versionado de esta instancia.

## Resultado esperado y estado {#expected-result-and-status}

La demo muestra navegación, edición local, presentación de eventos y los estados de recuperación que admite su modelo de escenarios. No valida sesiones reales de TikTok, OBS Browser Source, el comportamiento de Wry/nativo, un backend de producción ni varios equipos. Rankings sigue oculto; Changes de Automations es solo local, Variables revisadas es trabajo real del producto nativo, Changes de Overlays sigue siendo un seguimiento sin integrar y las puertas de instalación automática del actualizador son experimentales.

## Componentes y Markdown {#components-and-markdown}

`docs/examples/*.vue` aporta tanto el catálogo renderizado como los fragmentos de código. Los botones pequeños se muestran directamente en Markdown sin los estilos globales del escritorio. Los diálogos con estado, los ejemplos de layout y las páginas de la aplicación usan `DemoFrame`, que construye URLs validadas que respetan la base. Los ejemplos de los artículos cargan su iframe bajo demanda por defecto. Coloca los ejemplos enfocados junto a las instrucciones que demuestran:

```vue
<DemoFrame scenario="connection" locale="es" panel="connection" title="Practica tu primera conexión LIVE" />
```

La prop `panel` selecciona la consulta `embed` y la ruta enfocadas. Antes de activarse, un ejemplo de artículo muestra un lanzador neutro con su título y el control de carga; no imita la interfaz de la aplicación. Al pulsar se carga la interfaz real. Cada marco recibe un identificador de instancia aislado y Reiniciar limpia únicamente esa instancia. El enlace a la demo completa quita los modos enfocado y enmarcado y abre el workspace completo con su barra independiente. Mantén los pasos explicativos y los resultados esperados en Markdown para que el artículo siga siendo útil antes de cargar el ejemplo.

La página de inicio carga automáticamente el workspace real con `autoload` y `minimal`. Sus cinco pestañas de flujo seleccionan conexión, actividad en directo, automatización, overlays o puntos, y solo hay montado un iframe activo a la vez. Al cambiar de pestaña se sustituye ese marco en lugar de mantener cinco aplicaciones en ejecución. No hay interfaz de imitación ni vista previa de escenas.

```vue
<DemoFrame scenario="connection" locale="es" panel="connection" title="Prueba TikTools" autoload minimal />
```

`autoload` inicia el iframe cuando se monta el componente; `minimal` oculta el encabezado del artículo, los controles de lanzamiento y el pie de tarea del marco para usarlo dentro del escenario de la página de inicio. La interfaz real y el comportamiento del almacenamiento aislado son los mismos en ambos modos.

Todos los iframes de la documentación se renderizan con un ancho de viewport de escritorio fijo de **1280 píxeles CSS**. `DemoFrame` escala ese viewport desde fuera del iframe mediante una transformación CSS, de modo que las consultas de medios de la aplicación siguen usando el ancho de escritorio. **Ajuste automático** es la opción por defecto; también se puede elegir **25 %, 50 %, 75 % o 100 %**. Cambiar el zoom conserva el estado actual de la aplicación y no recarga el marco.

Los autores pueden fijar un valor numérico inicial de `scale` y sustituir la altura del viewport de escritorio con `viewportHeight`:

```vue
<DemoFrame scenario="connection" locale="es" panel="connection" title="Practica tu primera conexión LIVE" :scale="0.5" :viewport-height="720" />
```

El padre reserva espacio para el viewport escalado y su estado de carga para evitar que el contenido circundante se desplace. Usa las props del viewport para configurar el marco escalado. La opción pública `VITE_TIKTOOLS_PUBLIC_UI_KIT=1` expone el catálogo de componentes sin activar todas las herramientas de desarrollo del escritorio.

## Recuperación y verificación {#recovery-and-verification}

Reinicia el escenario después de simular un hueco o un fallo a propósito. Si contacta con un servicio externo, detente y corrige el límite de transporte. Comprueba por separado el contenido, el paquete de la demo y el ensamblado del sitio; compilar la documentación no demuestra corrección nativa. [Pruebas](testing.md) distingue la evidencia de host falso, navegador, Rust y aceptación manual.
