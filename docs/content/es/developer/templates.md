---
title: "Plantillas, perfiles y revisión del propietario"
docId: "developer.templates"
translationKey: "developer.templates"
locale: "es"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "64be7eef3e3a1f50957ea159e2fdce9a4ec857bf5f720964eb7a83a869d0b195"
translationRevision: "ee076347cd8bb0e080f83cb0bb81d65a44ce1e1b9c13b2b850a84809b9fb9163"
order: 160
---

# Plantillas, perfiles y revisión del propietario {#rule-templates-profiles-and-owner-review}

## Objetivo y requisitos {#goal-and-prerequisites}

Importa reglas reutilizables conservando propiedad local y recuperación. Necesitas un host privado, los proveedores de acciones instalados y un `.tiktemplate.json` o `.tikprofile.json` válido. Lee [automatizaciones](automations.md) antes de habilitar una regla importada. Importar configuración no demuestra que su integración externa sea accesible.

## Preparar el documento {#prepare-a-document}

Una plantilla v1 incluye `templateVersion`, identificador portable, esquema de parámetros, acciones y un evento vinculado. Un perfil contiene `profileVersion`, parámetros compartidos y plantillas incluidas. Los analizadores autoritativos están en `crates/tiktools-core/src/services/templates/` y `src/web/entities/rule-template/lib/`; las muestras de `tests/fixtures/templates/` mantienen su concordancia.

Los parámetros se combinan desde valores predeterminados del esquema hasta perfil, entrada y valores explícitos del diálogo/CLI. Un segmento completo <code v-pre>{{ params.* }}</code> conserva el tipo JSON; los incrustados producen texto. Las sustituciones de evento quedan para la ejecución. Los globales se resuelven después y no deben incrustarse como secretos de cuenta en documentos compartibles.

## Previsualizar e importar {#preview-and-import}

```sh
tiktools template import rules.tiktemplate.json --dry-run --param giftName=Rose
tiktools template import rules.tiktemplate.json --disabled --param giftName=Rose
tiktools template list
tiktools template profile-export --out backup.tikprofile.json
```

Los ejemplos suponen un archivo preparado y un host compatible activo. En la interfaz, Rule templates y la importación de perfiles preparan un candidato para revisión. El coordinador nativo `automation.library.*` controla transiciones atómicas y recuperación del resultado original; su esquema actual se descubre mediante [Control API](control-api.md).

Los manifiestos de plugins pueden declarar los mismos documentos de plantilla v1. Durante el ensamblado del snapshot, el host valida cada entrada, convierte su id al espacio `<pluginId>/<templateId>`, sella su procedencia del plugin y la coloca en `pluginTemplates` solo mientras ese plugin está instalado, activado y disponible. Las lecturas de la biblioteca del propietario fusionan esas entradas virtualmente: los ids ya presentes en el catálogo ganan, las copias de plugin no se persisten como plantillas de usuario y el siguiente snapshot las elimina tras desactivar o desinstalar.

## Resultado esperado y estado {#expected-result-and-status}

Las importaciones revisadas crean registros vinculados coherentes y conservan un diario del propietario. El catálogo Cloud guarda documentos de plantilla; importar perfiles y aplicar plantillas exige revisar enabled, sin asumir desactivación. Un proveedor ausente o deshabilitado causa un error de requisitos, sin sustituir acciones silenciosamente. El perfil seleccionado controla el contexto correspondiente; seleccionarlo no concede autoridad remota.

## Recuperación y verificación {#recover-and-verify}

Ante conflictos de revisión, conserva el candidato, carga una instantánea y revisa la diferencia real. Resuelve cualquier diario pendiente antes de crear otra intención. No conviertas una actualización fallida en una creación implícita. Ejecuta `bun scripts/task.ts test web rule-templates` y `bun scripts/task.ts test web library-journal`. El [servicio nativo](https://github.com/RemakeLive/TikTools-app/blob/remake/crates/tiktools-core/src/services/templates.rs) y los esquemas RPC sustituyen referencias antiguas a `src/web/views/behavior`.

## Detalles de operación {#operational-details}

Guarda el primer JSON como `docs-log.tiktemplate.json`; el segundo es un `docs-pack.tikprofile.json` completo de una entrada. Ambos desactivan acciones/eventos expresamente. Precedencia: default del schema → perfil → entrada → valores CLI/diálogo. Un span completo de parámetro conserva tipo; uno incrustado se vuelve texto. `cooldownMs` acepta un número en milisegundos o un único span completo de parámetro: la plantilla trae una cadencia por defecto que cada importación puede ajustar. Si falta enabled se usa true: emplea `--disabled` y revisa la comparación UI.

Límites actuales: 8 acciones y 12 filtros/plantilla, 32 plantillas/perfil; texto UI 64 KiB/plantilla y 256 KiB/perfil; expansión profundidad 64, 65.536 nodos, 256 KiB/registro y 8 MiB total. Ante exceso reduce contenido, no evites validación. Los límites de biblioteca, fuente y expansión son distintos. Sigue [recuperación de diario](automations.md#operational-details) antes de otro import si el resultado es incierto.

```json
{"templateVersion":1,"id":"docs-log","title":"Docs log","params":{"type":"object","properties":{"message":{"type":"string","default":"hello"}}},"actions":[{"name":"Log","typeId":"core.log","enabled":false,"config":{"message":"{{ params.message }}"}}],"event":{"name":"Chat","trigger":"tiktok.chat","enabled":false,"filters":[],"cooldownMs":1000,"cooldownScope":"global","runMode":"all"}}
```

```json
{"profileVersion":1,"id":"docs-pack","name":"Docs pack","description":"","params":{"message":"profile"},"templates":[{"params":{"message":"entry"},"template":{"templateVersion":1,"id":"docs-log","title":"Docs log","params":{"type":"object","properties":{"message":{"type":"string","default":"hello"}}},"actions":[{"name":"Log","typeId":"core.log","enabled":false,"config":{"message":"{{ params.message }}"}}],"event":{"name":"Chat","trigger":"tiktok.chat","enabled":false}}}]}
```

```sh
tiktools template import docs-log.tiktemplate.json --dry-run
tiktools template import docs-log.tiktemplate.json --disabled
tiktools template profile-import docs-pack.tikprofile.json --disabled
```
