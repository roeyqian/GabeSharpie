<p align="center">
  <img src="crates/core/assets/icon.png" width="128" height="128" alt="GabeSharpie icon">
</p>

<h1 align="center">GabeSharpie</h1>

<p align="center">
  <b>GabeSharpie is a Windows desktop editor for Steam application metadata, built with Rust and Slint.</b><br>
  Browse and edit application names, sort titles, developers, publishers, and release dates.<br>
  Save changes to Steam, manage local snapshots, and restore the latest backup.
</p>

<p align="center">
  <img alt="Rust Edition 2024" src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat-square&logo=rust">
  <img alt="Slint 1" src="https://img.shields.io/badge/Slint-1-2379f4?style=flat-square">
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows-0078d0?style=flat-square&logo=windows11&logoColor=white"><br>
  <img alt="Languages" src="https://img.shields.io/badge/Docs-4%20Languages-2ea44f?style=flat-square&logo=readthedocs&logoColor=white">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-Apache_2.0-orange?style=flat-square"></a>
  <img alt="Version 1.1.0" src="https://img.shields.io/badge/Version-1.1.0-6366f1?style=flat-square">
  <a href="https://github.com/roeyqian/GabeSharpie/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/roeyqian/GabeSharpie?style=flat-square&color=6366f1"></a>
</p>

## Documentation

See `docs/` for project documentation organized by language, including features, runtime files, usage workflows, and troubleshooting. The application interface supports English and Simplified Chinese.

| ![EN](https://flagcdn.com/16x12/us.png) [English](docs/English/General.md) | ![CS](https://flagcdn.com/16x12/cn.png) [简体中文](docs/ChineseS/General.md) | ![JA](https://flagcdn.com/16x12/jp.png) [日本語](docs/Japanese/General.md) | ![ES](https://flagcdn.com/16x12/es.png) [Español](docs/Spanish/General.md) |
| --- | --- | --- | --- |

## Project Structure

The Cargo workspace has two members. `crates/app/` builds `GabeSharpie.exe`, embeds the Windows icon, and calls `gabesharpiecore::run()`. `crates/core/` contains the application and compiles the Slint interface. The root `Cargo.toml` defines shared versions and dependencies.

Paths below are relative to `crates/core/`.

| Path | Function |
| --- | --- |
| `assets/` | Application icons and English/Chinese language JSON files |
| `gui/` | Slint interface |
| `src/lib.rs` | Application startup, window state, and interface events |
| `src/appinfo.rs` | Steam appinfo parsing, writing, backup, and restoration |
| `src/state.rs` | Application list, metadata editing, snapshots, and modification records |
| `src/config.rs` | Steam path detection and TOML configuration persistence |
| `src/lang.rs` | System locale detection and language catalog loading |
| `src/diagnostics.rs` | Fatal error dialogs and error logging |
| `build.rs` | Slint compilation |

## Getting Started

#### Build and Run

Use Windows with the Rust toolchain and `cargo` installed. Gabe Sharpie detects Steam's v42 shards (`appcache/appinfo/appinfo_XX.vdf`) first, then the legacy v40/v41 `appcache/appinfo.vdf`. Run commands from the workspace root.

Exit Steam before saving or undoing. Backups are stored in `%LOCALAPPDATA%\RoeyQian\GabeSharpie\backups\<cache-path-hash>\` as `appinfo.vdf.bak` (v40/v41) or `GabeSharpie.v42.bak` (v42). Undo imports a previous Steam-side backup if the corresponding local backup is missing. For v42, only changed shards are replaced and retained for one undo. If Steam has updated a target shard, the operation stops to protect its changes. Imports that alter indexed fields such as app type or release state are rejected.

```powershell
cargo run --release
```

The default Steam directory is `C:\Program Files (x86)\Steam`. For another location, set `STEAM_PATH` to the Steam directory before launching:

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

To build the release executable:

```powershell
cargo build --release
```

The executable is written to `target/release/GabeSharpie.exe`. You can also use `cargo run -p app --release` to select the entry crate explicitly.

The build compiles the interface and embeds the icon; it does not copy runtime language files or generate configuration. For distribution, copy `crates/core/assets/lang/` to `assets/lang/` beside the executable. Development builds can fall back to the core crate's source assets directory. `lang.toml` stays beside the executable. Startup initializes `base.toml` and `steam.toml` in `%LOCALAPPDATA%\RoeyQian\GabeSharpie\config\`, copying missing files from the old `config/` beside the executable when available. Original files are left intact.

#### Checks

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

## License

GabeSharpie is licensed under the Apache License 2.0. See [LICENSE](LICENSE) for licensing information.
