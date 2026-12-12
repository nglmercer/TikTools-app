---
title: "Desarrollo de plugins"
docId: "developer.plugins.index"
translationKey: "developer.plugins.index"
locale: "es"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "8a0f1fe705edfbb100b8dffe895c5f43eb293b9fccafe21493ac7026f247b696"
translationRevision: "330be8fbec717a8a630b09f0177109ccec983b75d14413e9ccff6633d14e641c"
order: 240
---

# Desarrollo de plugins {#plugin-development-overview}

## Objetivo y requisitos {#goal-and-prerequisites}

Elige el límite más pequeño que proporcione tu integración. TikTools descubre paquetes en raíces integradas, de usuario y de desarrollo; añadir un paquete no exige compilar un plugin concreto dentro del host. Usa devkit/SDK compatibles y un perfil privado antes de probar efectos.

## Seguir el recorrido de autoría {#follow-the-authoring-path}

1. Empieza con [inicio rápido](quickstart.md) para crear, validar y compilar un paquete aislado.
2. Elige [runtime](runtimes.md) según dependencias nativas y confianza, no solo por extensión.
3. Declara [permisos e interfaz](permissions-ui.md) para que el host revise efectos y renderice configuración.
4. Usa [empaquetado y registro](packaging-registry.md) para integridad, confianza del editor y actualizaciones.

La autoridad Rust es [`tiktools-plugin-api`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-api): validación de manifiestos, protocolo y contratos de interfaz. [`tiktools-plugin-sdk`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-sdk) proporciona la API Rust; `@tiktools/plugin-sdk` contiene utilidades TypeScript y el [esquema del editor](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-sdk/plugin.schema.json). La carga corresponde a `crates/tiktools-plugin-loader`, no al frontend.

## Entender las contribuciones {#understand-contributions}

Una acción solicita efectos mediante resultados tipados. Las fuentes publican disparadores; los observadores reciben sobres estables `{topic,data}` con entrega acotada. Los procesadores añaden evidencia sin efectos en `event.intel`, con plazos, combinación determinista y aislamiento de salud. Ajustes/acciones declarativos permiten configuración habitual renderizada por el host. Una página compilada usa un intermediario restringido en su propio marco/ventana; su script nunca integra el runtime Vue principal.

Las plantillas del manifiesto aportan documentos de reglas listos para usar, no efectos ejecutables. El host las valida y las pone en espacio de nombres, luego las expone en la galería de plantillas de automatización solo mientras el plugin está instalado, activado y disponible; desactivar o desinstalar las elimina del siguiente snapshot. Usa el mismo contrato de texto localizado para títulos, descripciones y texto de parámetros de plantillas para que el texto de la galería siga el idioma de la interfaz.

```sh
bun scripts/task.ts test bun packages
bun scripts/task.ts rust test -p tiktools-plugin-api --locked
```

Son comprobaciones dirigidas del host/SDK, no validación de cualquier paquete externo.

## Resultado esperado y estado {#expected-result-and-status}

Existen rutas nativa, proceso, declarativa y `napi-vm` sobre QuickJS. WASM es una ranura opcional sin motor general activo en compilaciones normales. Las integraciones de ejemplo viven en [plugins-example-tiktools](https://github.com/nglmercer/plugins-example-tiktools); aparecer en documentos antiguos no las convierte en funciones integradas.

## Recuperación {#recovery}

Si falla el descubrimiento, revisa compatibilidad, precedencia de raíces, destino y entrada. Si se deniega una intención, comprueba capacidades declaradas y concedidas sin eludir al host. Un inicio incierto exige reconciliación antes de sustituirlo. Los límites nativo/proceso mantienen confianza a nivel del sistema; el nombre del runtime no demuestra aislamiento.
