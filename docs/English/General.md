# English

| [Introduction](#introduction) | [Features](#features) | [Build & Run](#build--run) | [Runtime Files](#runtime-files) | [Usage](#usage) | [Troubleshooting](#troubleshooting) | [License](#license) |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|

---

## Introduction

`GabeSharpie` is a Windows desktop tool built with Rust + Slint for viewing and editing application metadata in the local Steam `appcache/appinfo.vdf`. The interface supports English and Simplified Chinese, selected initially from the system locale.

## Features

| Feature | Description |
| --- | --- |
| Application browsing | Search by name and filter by All / Program / DLC |
| Metadata editing | Edit name, sort title, developer, publisher, original release date, and Steam release date; update memory and mark changes immediately |
| Steam read/write | Reload Steam data and save changes to `appinfo.vdf` |
| Local snapshots | Save the full current list and metadata; apply snapshots to memory by application ID |
| Backup and restoration | Create a `.bak` before each save and restore it with Undo |
| Modification records | Write `modifications.json` when saving to Steam and reapply those records at the next startup |

## Build & Run

### Requirements

- Windows.
- Rust toolchain with `cargo` and support for Rust edition 2024.
- A local Steam installation containing `appcache/appinfo.vdf`.

Run from the workspace root:

```powershell
cargo run --release
```

The default Steam directory is `C:\Program Files (x86)\Steam`. For a different installation, set the environment variable to the Steam root before launching:

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### Build Release

```powershell
cargo build --release
```

The output is `target/release/GabeSharpie.exe`. For distribution, copy `crates/core/assets/lang/` to `assets/lang/` beside the executable. The build scripts do not copy resources or generate configuration.

Language resources are read beside the executable first, falling back to the core crate's source assets directory recorded at compile time if that directory is absent. Startup reads the JSON resources even when `lang.toml` already exists, so include them in distributions.

### Development Checks

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

## Runtime Files

`config/` and `backups/` are relative to `%LOCALAPPDATA%\RoeyQian\GabeSharpie\`. Backups are grouped by Steam cache path hash. `lang.toml` and `assets/` remain beside the executable. Missing files are copied from the old locations at startup (configuration) or on Undo (backups). Originals are preserved.

| Path | Purpose |
| --- | --- |
| `config/base.toml` | Window size, position, fullscreen state, and left panel width |
| `config/steam.toml` | Local application list and metadata snapshot |
| `lang.toml` | English/Chinese language catalog initialized from JSON resources |
| `assets/lang/en.json`, `assets/lang/zh.json` | Language defaults read at startup |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json` | Original/modified metadata recorded when saving to Steam and reapplied at startup |
| `<Steam directory>\appcache\appinfo.vdf` | Source Steam application metadata |
| `backups/<hash>/appinfo.vdf.bak`, `backups/<hash>/GabeSharpie.v42.bak` | Backup from before the latest save (legacy or v42) |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log` | Appended fatal error log |
| `%TEMP%\GabeSharpie\startup.log` | Fallback when the primary log cannot be written |

Startup creates missing `config/base.toml`, `config/steam.toml`, and `lang.toml`. Unreadable or invalid TOML files are replaced with defaults; back up custom content you need to retain. The executable directory must be writable.

## Usage

### Edit Steam Metadata

1. Close Steam and start the tool.
2. Click `Load from Steam` to read the current file from disk.
3. Search by name or select a category, then check the application's ID.
4. Edit the name, sort title, developer, publisher, and dates in the right panel. Changes update memory immediately and have not yet been written to Steam.
5. Review the application and fields, then click `Save to Steam` to write the file and modification records.
6. To restore the file from before the latest save, click `Undo Modifications`.

Editing the name also updates its Simplified Chinese localized value. Developer and publisher values are also written to the corresponding association fields. Use `YYYY-MM-DD` for dates, for example `2026-05-04`; unparseable dates are ignored.

### Save and Apply Local Snapshots

1. Click `Save to Local` to save the full current application list and metadata to `config/steam.toml`, regardless of search and category filters.
2. Before applying a snapshot, click `Load from Steam`, then `Load from Local`.
3. Check application IDs, names, and fields, then click `Save to Steam` when ready.

Snapshots match applications by ID and only affect IDs present in the current data. They replace the entire metadata of each matching application and mark it as modified, rather than merging only the form fields. An old snapshot can overwrite later Steam metadata updates, so reload current Steam data first and review the snapshot results.

### Backups and Modification Records

- Each save overwrites `.bak`, retaining only the file from before the latest save. Keep a separate copy of important original files.
- `Undo Modifications` restores the entire backup, reloads data, and clears modification flags and records; it does not undo individual fields.
- Live edits and snapshot loading update memory without immediately writing `modifications.json`. Save locally or to Steam before closing.
- Startup reapplies existing modification records. `Load from Steam` rereads disk data but does not clear existing modification flags or records.

## Troubleshooting

| Problem | Action |
| --- | --- |
| Cannot find `appinfo.vdf` | Confirm Steam has generated the file and point `STEAM_PATH` to the Steam root |
| Missing language resources | Check for `assets/lang/en.json` and `assets/lang/zh.json` beside the executable |
| Unexpected snapshot results | Run `Load from Steam`, then `Load from Local`; check IDs and snapshot age before saving |
| Save fails | Close Steam and check file permissions and disk space |
| Date does not change | Enter a valid `YYYY-MM-DD` date |
| Undo fails | Check the corresponding backup under `backups/` in Local AppData |
| Fatal startup or runtime error | Read the dialog's full error and log path; the process exits with a nonzero status. If both log locations fail, the dialog reports the write errors |

## License

This project is licensed under the Apache License 2.0. See [LICENSE](../../LICENSE).
