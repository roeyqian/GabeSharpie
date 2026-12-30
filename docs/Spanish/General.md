# Español

| [Introducción](#introducción) | [Funciones](#funciones) | [Compilación y ejecución](#compilación-y-ejecución) | [Archivos de ejecución](#archivos-de-ejecución) | [Uso](#uso) | [Solución de problemas](#solución-de-problemas) | [Licencia](#licencia) |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|

---

## Introducción

`GabeSharpie` es una herramienta de escritorio para Windows, desarrollada con Rust + Slint, que permite consultar y editar los metadatos de aplicaciones en el archivo local de Steam `appcache/appinfo.vdf`. La interfaz admite inglés y chino simplificado; el idioma inicial se selecciona según el sistema.

## Funciones

| Función | Descripción |
| --- | --- |
| Lista de aplicaciones | Búsqueda por nombre y filtros All / Program / DLC |
| Edición de metadatos | Nombre, título de ordenación, desarrollador, editor, fecha de lanzamiento original y en Steam; actualización inmediata en memoria y marcado de cambios |
| Lectura y escritura de Steam | Recarga de datos y guardado de cambios en `appinfo.vdf` |
| Instantáneas locales | Guardado de la lista completa y sus metadatos; aplicación en memoria por ID de aplicación |
| Copia y restauración | Creación de `.bak` antes de cada guardado y restauración mediante la opción de deshacer |
| Registro de cambios | Escritura de `modifications.json` al guardar en Steam y reaplicación al iniciar |

## Compilación y ejecución

### Requisitos

- Windows.
- Herramientas de Rust con `cargo` y compatibilidad con la edición 2024.
- Instalación local de Steam que contenga `appcache/appinfo.vdf`.

Ejecuta desde la raíz del repositorio:

```powershell
cargo run --release
```

El directorio predeterminado de Steam es `C:\Program Files (x86)\Steam`. Si está instalado en otra ubicación, indica su directorio raíz antes de iniciar:

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### Compilar la versión de distribución

```powershell
cargo build --release
```

El resultado es `target/release/GabeSharpie.exe`. Para distribuirlo, copia `crates/core/assets/lang/` a `assets/lang/` junto al ejecutable. Los scripts de compilación no copian recursos ni generan configuraciones.

Los idiomas se leen primero junto al ejecutable. Si ese directorio no existe, se usa el directorio de recursos del código fuente de core registrado durante la compilación. El inicio requiere los recursos JSON incluso si ya existe `lang.toml`; inclúyelos en la distribución.

### Comprobaciones de desarrollo

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

## Archivos de ejecución

`config/` y `backups/` están en `%LOCALAPPDATA%\RoeyQian\GabeSharpie\`. Las copias se agrupan por el hash de la ruta de caché de Steam. `lang.toml` y `assets/` permanecen junto al ejecutable. Si falta un archivo, se copia de la ubicación anterior al iniciar (configuración) o al deshacer (copias de seguridad). Se conservan los originales.

| Ruta | Finalidad |
| --- | --- |
| `config/base.toml` | Tamaño y posición de ventana, pantalla completa y ancho del panel izquierdo |
| `config/steam.toml` | Instantánea local de la lista y los metadatos |
| `lang.toml` | Catálogo de inglés y chino inicializado desde los recursos JSON |
| `assets/lang/en.json`, `assets/lang/zh.json` | Valores predeterminados de idioma leídos al iniciar |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json` | Metadatos originales y modificados registrados al guardar en Steam y reaplicados al iniciar |
| `<directorio de Steam>\appcache\appinfo.vdf` | Archivo de metadatos de Steam |
| `backups/<hash>/appinfo.vdf.bak`, `backups/<hash>/GabeSharpie.v42.bak` | Copia anterior al último guardado |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log` | Registro acumulativo de errores fatales |
| `%TEMP%\GabeSharpie\startup.log` | Registro alternativo si no se puede escribir en el principal |

Al iniciar se crean `config/base.toml`, `config/steam.toml` y `lang.toml` si faltan. Si estos TOML no se pueden leer o analizar, se sobrescriben con valores predeterminados; conserva una copia de las personalizaciones necesarias. El directorio del ejecutable debe permitir escritura.

## Uso

### Editar metadatos de Steam

1. Cierra Steam e inicia la herramienta.
2. Pulsa `Load from Steam` para leer el archivo actual del disco.
3. Busca por nombre o categoría y verifica el ID de la aplicación.
4. Edita nombre, título de ordenación, desarrollador, editor y fechas en el panel derecho. Los cambios se aplican a la memoria y todavía no se escriben en Steam.
5. Revisa la aplicación y sus campos; pulsa `Save to Steam` para escribir el archivo y los registros de cambios.
6. Para recuperar el archivo anterior al último guardado, pulsa `Undo Modifications`.

Cambiar el nombre también actualiza su valor localizado en chino simplificado. El desarrollador y el editor se escriben además en los campos de asociación correspondientes. Las fechas usan `YYYY-MM-DD`, por ejemplo `2026-05-04`; se ignoran las que no se puedan interpretar.

### Guardar y aplicar instantáneas locales

1. Pulsa `Save to Local` para guardar la lista completa y los metadatos en `config/steam.toml`, independientemente de los filtros de búsqueda y categoría.
2. Antes de aplicar una instantánea, pulsa primero `Load from Steam` y después `Load from Local`.
3. Verifica los ID, nombres y campos; pulsa `Save to Steam` cuando estén correctos.

Las instantáneas se emparejan por ID y solo afectan a los ID presentes en los datos actuales. Reemplazan todos los metadatos de cada aplicación coincidente y la marcan como modificada; no se limitan a combinar los campos del formulario. Una instantánea antigua puede sobrescribir actualizaciones posteriores de Steam, por lo que conviene recargar sus datos actuales y revisar el resultado.

### Copias y registros de cambios

- Cada guardado sobrescribe `.bak`; solo conserva el archivo anterior al último guardado. Mantén una copia independiente de los originales importantes.
- `Undo Modifications` restaura la copia completa, recarga los datos y borra las marcas y registros de cambios; no deshace campos individuales.
- La edición inmediata y la carga de instantáneas actualizan la memoria sin escribir enseguida en `modifications.json`. Guarda localmente o en Steam antes de cerrar.
- Al iniciar se reaplican los registros existentes. `Load from Steam` vuelve a leer el disco, pero no borra las marcas ni los registros de cambios existentes.

## Solución de problemas

| Problema | Acción |
| --- | --- |
| No se encuentra `appinfo.vdf` | Comprueba que Steam lo haya generado y que `STEAM_PATH` apunte a su directorio raíz |
| Faltan recursos de idioma | Verifica `assets/lang/en.json` y `assets/lang/zh.json` junto al ejecutable |
| Resultado inesperado al cargar una instantánea | Ejecuta `Load from Steam` y luego `Load from Local`; revisa los ID y la antigüedad de la instantánea antes de guardar |
| Error al guardar | Cierra Steam y comprueba permisos y espacio en disco |
| No cambia la fecha | Introduce una fecha válida en formato `YYYY-MM-DD` |
| Error al deshacer | Comprueba la copia correspondiente en `backups/` dentro de Local AppData |
| Error fatal al iniciar o ejecutar | Consulta el error completo y la ruta del registro en el diálogo; el proceso termina con un código distinto de cero. Si fallan ambos registros, el diálogo muestra los errores de escritura |

## Licencia

Este proyecto utiliza la licencia Apache License 2.0. Consulta [LICENSE](../../LICENSE).
