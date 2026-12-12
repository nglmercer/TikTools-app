---
title: "Plataformas y compilación nativa en Termux"
docId: "developer.platforms"
translationKey: "developer.platforms"
locale: "es"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "85fe0adf8ccb0c20cab16d937c1f6f4f65926783f961885b9cc0182094f48897"
translationRevision: "fe27bcb20653d143c7c6f797fb3dadb61ccb933c776a8ea9854833e5b83e934e"
order: 20
---

# Plataformas y compilación nativa en Termux {#platforms-and-native-termux-builds}

## Objetivo y requisitos {#goal-and-prerequisites}

Elige una compilación que corresponda al sistema de destino. El desarrollo de escritorio requiere Bun 1.4.4, Rust 1.95 o posterior y las dependencias WebView indicadas en [preparación](setup.md). Termux compila la CLI de Rust directamente en el directorio privado de Android; el almacenamiento compartido no sirve para ejecutables ni sockets Unix.

## Compilar el host adecuado {#build-the-appropriate-host}

Windows utiliza MSVC Build Tools y WebView2. Strawberry Perl nativo permite compilar OpenSSL incluido; no lo sustituyas por Perl de MSYS. El escritorio Linux necesita GTK3, WebKitGTK 4.1, bibliotecas de desarrollo de audio y `pkg-config`. La integración de Winit/Wry pertenece a `crates/tiktools-desktop/src/platform.rs`; los servicios del núcleo permanecen independientes de la ventana.

En un teléfono ARM64, comprueba primero que `rustc -vV` indique `aarch64-linux-android`. En Termux:

```sh
pkg install git rust clang make cmake pkg-config python protobuf ca-certificates nodejs
export CARGO_BUILD_JOBS=2
node scripts/termux/check.ts
cargo build -p tiktools-cli --locked
./target/debug/tiktools --standalone system info
```

Aquí Cargo es deliberado: compilar y ejecutar `tiktools` en el teléfono no requiere Bun ni Node. Solo los scripts auxiliares necesitan Node 22.18 o posterior, que los ejecuta directamente sin paso de compilación. En un escritorio con Bun, ejecuta Cargo mediante `bun scripts/task.ts rust ...` para conservar la configuración del enlazador y la caché. Para usar dos terminales del teléfono, inicia `./target/debug/tiktools host --ipc` y conserva el mismo `TIKTOOLS_HOME` en las llamadas siguientes.

## Resultado esperado y estado {#expected-result-and-status}

IPC local, SQLite y los plugins portables de proceso/QuickJS tienen rutas Android implementadas. Los ejecutables de proceso deben dirigirse a Android/Bionic. Android no admite bibliotecas nativas ni complementos `.node`. Audio, atajos, notificaciones, selectores de archivos y WebView de escritorio carecen de backend telefónico. El control remoto es un plugin instalable (consulta [clientes remotos](remote-client.md)); esta compilación no tiene perfiles remotos persistidos, así que nada depende de un almacén de credenciales de Android.

## Verificación y recuperación {#verify-and-recover}

Ejecuta `node scripts/termux/doctor.ts`, `node scripts/termux/test.ts` y `node scripts/termux/smoke.ts` desde la raíz del checkout. Indica las comprobaciones de frontend omitidas. Ante símbolos C++ ausentes en `protoc`, compara `env -u LD_LIBRARY_PATH protoc --version` antes de cambiar bibliotecas. Repara un almacén CA ausente sin desactivar su validación. La compilación cruzada no demuestra aceptación en el teléfono. La [script de validación de Termux](https://github.com/RemakeLive/TikTools-app/blob/remake/scripts/termux/smoke.ts) detalla las pruebas y restricciones.

## Detalles de operación {#operational-details}

Para navegador local, construye assets con index.html y CLI con `local-web`. Retira overrides heredados y usa `TIKTOOLS_HOME` descartable; inicia primero host IPC. En otra terminal con la misma raíz ejecuta el adaptador, abre enlace loopback o introduce código de seis dígitos de un uso (cinco minutos). Detén adaptador y host por separado. Loopback/pairing no ofrecen acceso remoto/LAN. Termux necesita toolchain Android nativo y assets web; binario Linux desktop no es Android.

```sh
bun scripts/task.ts frontend-build
bun scripts/task.ts rust build -p tiktools-cli --features local-web --locked
export TIKTOOLS_HOME=/absolute/path/disposable-home
target/debug/tiktools host --ipc
```

```sh
export TIKTOOLS_HOME=/absolute/path/disposable-home
target/debug/tiktools web --assets /absolute/path/to/TikTools/dist/web --port 4174
```
