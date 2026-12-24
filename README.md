# GabeSharpie

[**中文**](#中文) **|** [**English**](#english)

---

## 中文

### 项目简介

`GabeSharpie` 是一个基于 Rust + Slint 的 Windows 桌面工具，用于查看和编辑 Steam 的 `appcache/appinfo.vdf` 中常见的应用元数据（例如名称、开发商、发行商、发布日期等）。

### 主要功能

- 图形界面浏览应用列表，支持搜索与分类（全部 / 程序 / DLC）
- 实时编辑应用信息并在内存中更新列表
- 将修改写回 `appinfo.vdf`
- 保存与加载本地快照（`steam.toml`）
- 自动备份并支持撤销（通过 `.bak` 备份恢复）
- 中英文界面切换（默认根据系统语言自动选择）

### 环境要求

- Windows（项目面向 Windows 使用场景）
- Rust 工具链（建议使用稳定版）
- 本地 Steam 客户端（需要存在 `appcache/appinfo.vdf`）

### 快速开始

1. 安装 Rust（若尚未安装）。
2. 克隆仓库并进入项目目录。
3. 运行：

```powershell
cargo run --release
```

如果 Steam 不在默认路径 `C:\Program Files (x86)\Steam`，请先设置环境变量：

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### 项目结构与构建

项目参照 Newbee Toy 使用两个 crate 的 Cargo workspace，版本和依赖统一定义在根目录 `Cargo.toml`。

| 路径 | 职责 |
| --- | --- |
| `crates/app/` | `GabeSharpie.exe` 入口及 Windows 图标资源编译 |
| `crates/core/src/lib.rs` | 应用启动、界面事件和错误诊断入口 |
| `crates/core/src/` | Steam 数据读写、配置、语言、应用状态与诊断模块 |
| `crates/core/gui/` | Slint 界面 |
| `crates/core/assets/` | 应用图标与语言 JSON 文件 |
| `crates/core/build.rs` | Slint 界面编译 |

在仓库根目录执行 `cargo run --release` 或 `cargo build --release`，输出仍为 `target/release/GabeSharpie.exe`。也可使用 `cargo run -p app --release` 单独指定入口 crate。

分发时，将 `crates/core/assets/lang/` 复制到可执行文件旁的 `assets/lang/`。开发时仍支持从 core crate 的资源目录读取语言文件；已有的 `lang.toml` 位于可执行文件旁，加载行为保持不变。

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

### 配置与数据文件

- `config/base.toml`：窗口尺寸、位置、分栏宽度等界面配置（位于可执行文件旁）
- `config/steam.toml`：本地快照文件
- `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json`：未写回前的修改记录
- `appinfo.vdf.bak`：保存前自动创建的备份文件

### 使用提示

- 启动或运行失败时会弹出错误对话框，显示完整原因及日志路径，程序以非零退出码退出。
- 错误日志追加保存至 `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log`；无法写入时尝试 `%TEMP%\GabeSharpie\startup.log`。两处均失败时，弹窗会显示日志写入错误。

- 建议在 Steam 关闭时再写入数据，降低文件冲突风险。
- 修改前请确认已做好备份（工具会自动生成 `.bak`，但仍建议额外备份）。
- 日期格式请使用 `YYYY-MM-DD`（例如 `2026-05-04`）。

### 许可证

本项目采用 Apache License 2.0 协议，详见仓库根目录的 `LICENSE` 文件。

---

## English

### Overview

`GabeSharpie` is a Windows desktop tool built with Rust + Slint for viewing and editing common metadata in Steam `appcache/appinfo.vdf` (for example: name, developer, publisher, and release dates).

### Features

- GUI list browsing with search and category filters (All / Program / DLC)
- Live metadata editing with immediate in-memory updates
- Save changes back to `appinfo.vdf`
- Save and load local snapshots (`steam.toml`)
- Automatic backup and undo support (restore from `.bak`)
- English/Chinese UI switching (auto-detected by system locale)

### Requirements

- Windows (the project targets Windows usage)
- Rust toolchain (stable recommended)
- Local Steam client with `appcache/appinfo.vdf`

### Quick Start

1. Install Rust if needed.
2. Clone this repository and enter the project directory.
3. Run:

```powershell
cargo run --release
```

If Steam is not installed in the default path `C:\Program Files (x86)\Steam`, set `STEAM_PATH` first:

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### Project Structure and Build

Following Newbee Toy, the project uses a Cargo workspace with two crates. Versions and dependencies are defined in the root `Cargo.toml`.

| Path | Responsibility |
| --- | --- |
| `crates/app/` | `GabeSharpie.exe` entry point and Windows icon resource compilation |
| `crates/core/src/lib.rs` | Application startup, UI events, and diagnostic entry point |
| `crates/core/src/` | Steam data, configuration, localization, state, and diagnostics |
| `crates/core/gui/` | Slint interface |
| `crates/core/assets/` | Application icons and language JSON files |
| `crates/core/build.rs` | Slint interface compilation |

Run `cargo run --release` or `cargo build --release` from the workspace root. The output remains `target/release/GabeSharpie.exe`. Use `cargo run -p app --release` to select the entry crate explicitly.

For distribution, copy `crates/core/assets/lang/` to `assets/lang/` beside the executable. Development builds can still read languages from the core crate's assets directory. The existing `lang.toml` remains beside the executable and is loaded as before.

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

### Configuration and Data Files

- `config/base.toml`: window size/position and UI layout settings (next to the executable)
- `config/steam.toml`: local snapshot file
- `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json`: pending modifications cache
- `appinfo.vdf.bak`: backup created before save

### Usage Notes

- Fatal errors show a native dialog with the full error chain and log location; the process exits with a nonzero status.
- Errors are appended to `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log`, falling back to `%TEMP%\GabeSharpie\startup.log`. If both locations fail, the dialog reports the log write error.

- Close Steam before writing changes to reduce file lock/conflict risk.
- Keep your own backup before large edits (the tool creates `.bak`, but extra backup is still recommended).
- Date input format: `YYYY-MM-DD` (for example, `2026-05-04`).

### License

This project is licensed under the Apache License 2.0. See `LICENSE` for details.
