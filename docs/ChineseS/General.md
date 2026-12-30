# 简体中文

| [项目简介](#项目简介) | [已实现功能](#已实现功能) | [运行与构建](#运行与构建) | [运行时文件](#运行时文件) | [使用说明](#使用说明) | [问题排查](#问题排查) | [许可证](#许可证) |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|

---

## 项目简介

`GabeSharpie` 是使用 Rust + Slint 构建的 Windows 桌面工具，用于查看和编辑本地 Steam AppInfo 缓存中的应用元数据。界面支持简体中文和英文，默认根据系统语言选择。

## 已实现功能

| 功能 | 说明 |
| --- | --- |
| 应用浏览 | 按名称搜索，按所有 / 程序 / 扩展包筛选 |
| 元数据编辑 | 编辑名称、排序标题、开发者、发行商、原始发行日期和 Steam 发行日期；实时更新内存并标记修改 |
| Steam 读写 | 从 Steam 重新加载数据，将修改写回 AppInfo 缓存 |
| 本地快照 | 保存当前完整列表及元数据，按应用 ID 将快照应用到内存 |
| 备份与恢复 | 每次写回前创建 `.bak`，通过撤销操作恢复该备份 |
| 修改记录 | 保存到 Steam 时写入 `modifications.json`，下次启动时重新应用记录 |

## 运行与构建

### 环境要求

- Windows。
- Rust 工具链，包含 `cargo`，支持 Rust 2024 edition。
- 本地 Steam 客户端，存在 v42 分片（优先）或 v40/v41 单文件缓存。

在仓库根目录执行：

```powershell
cargo run --release
```

默认 Steam 目录为 `C:\Program Files (x86)\Steam`。如果安装在其他位置，启动前设置环境变量，值应为 Steam 根目录：

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### 构建发布版

```powershell
cargo build --release
```

产物为 `target/release/GabeSharpie.exe`。分发时将 `crates/core/assets/lang/` 复制到可执行文件旁的 `assets/lang/`。构建脚本不会复制资源或生成配置。

语言资源优先从可执行文件旁读取，找不到该目录时回退到编译时 core crate 的源码资源目录。即使已有 `lang.toml`，启动仍需读取 JSON 语言资源，因此分发时必须携带它们。

### 开发检查

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

## 运行时文件

`config/` 和 `backups/` 位于 `%LOCALAPPDATA%\RoeyQian\GabeSharpie\` 下，备份按 Steam 缓存路径的哈希值分目录存放。`lang.toml` 和 `assets/` 仍在可执行文件旁。新位置缺少相应文件时，启动会复制旧配置，撤销会复制 Steam 目录中的旧备份，均保留原文件。

| 路径 | 用途 |
| --- | --- |
| `config/base.toml` | 窗口尺寸、位置、全屏状态和左侧面板宽度 |
| `config/steam.toml` | 本地应用列表与元数据快照 |
| `lang.toml` | 中英文语言目录，从 JSON 资源初始化 |
| `assets/lang/en.json`、`assets/lang/zh.json` | 启动时读取的语言默认值 |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json` | 保存到 Steam 时写入的原始 / 修改后元数据记录，启动时重新应用 |
| `<Steam目录>\appcache\appinfo\appinfo_XX.vdf` | v42 分片，XX 为十六进制编号 |
| `backups/<hash>/GabeSharpie.v42.bak` | 最近一次有实际变化的分片备份。撤销时若分片已被其他程序更新，工具会停止恢复 |
| `<Steam目录>\appcache\appinfo.vdf` | v40/v41 单文件缓存 |
| `backups/<hash>/appinfo.vdf.bak` | 最近一次保存前的备份 |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log` | 追加写入的致命错误日志 |
| `%TEMP%\GabeSharpie\startup.log` | 主日志位置不可写时的备用日志 |

启动时会生成缺失的 `config/base.toml`、`config/steam.toml` 和 `lang.toml`。这些 TOML 文件无法读取或解析时，会被默认值覆盖；需要保留的自定义内容应另行备份。程序需要对可执行文件所在目录具有写权限。

## 使用说明

### 编辑 Steam 元数据

1. 关闭 Steam，启动工具。
2. 点击 `从Steam加载`，读取当前磁盘数据。
3. 按名称搜索，或使用分类筛选找到应用，核对应用 ID。
4. 在右侧编辑名称、排序标题、开发者、发行商和日期。表单实时更新内存，尚未写回 Steam。
5. 检查应用和字段后，点击 `保存到Steam`，写回文件并保存修改记录。
6. 如需恢复最近一次保存前的文件，点击 `撤销修改`。

名称编辑也会更新简体中文本地化名称；开发者和发行商还会同步写入相应的关联字段。日期使用 `YYYY-MM-DD`，例如 `2026-05-04`；无法解析的日期会被忽略。

### 保存和应用本地快照

1. 点击 `保存到本地`，将当前完整应用列表及元数据保存到 `config/steam.toml`，不受当前搜索和分类筛选限制。
2. 应用快照前，先点击 `从Steam加载`，再点击 `从本地加载`。
3. 检查目标应用的 ID、名称和字段，确认后再点击 `保存到Steam`。

快照按应用 ID 匹配，仅处理当前数据中存在的 ID；它会替换匹配应用的整份元数据，并将其标记为已修改，而不是只合并表单字段。旧快照可能覆盖 Steam 后续更新的内容，因此应先加载最新 Steam 数据，再审查快照结果。

### 备份和修改记录

- `.bak` 只保留一次备份；重要原始文件请另行备份。v42 只写入有变化的分片，若快照修改了类型、发布状态等索引字段，程序会拒绝写入。
- `撤销修改` 会恢复整个备份文件，重新加载数据，并清空修改标记和修改记录，不是逐字段撤销。
- 实时表单编辑和加载快照只更新内存，不会立即写入 `modifications.json`；关闭前请保存到本地或 Steam。
- 启动会重新应用已有修改记录；`从Steam加载` 重新读取磁盘数据，但不会清空既有修改标记和记录。

## 问题排查

| 问题 | 处理方法 |
| --- | --- |
| 找不到 AppInfo 缓存 | 确认 Steam 已生成分片或旧版单文件，将 `STEAM_PATH` 指向 Steam 根目录 |
| 找不到语言资源 | 确认可执行文件旁存在 `assets/lang/en.json` 和 `assets/lang/zh.json` |
| 加载快照后内容异常 | 先 `从Steam加载`，再 `从本地加载`；核对应用 ID 和快照的新旧程度，确认后再写回 |
| 保存失败 | 关闭 Steam，检查文件写权限和磁盘空间 |
| 日期未生效 | 使用有效的 `YYYY-MM-DD` 日期 |
| 撤销失败 | 退出 Steam，确认对应版本的备份存在，且目标分片未被其他程序更新 |
| 启动或运行中出现致命错误 | 查看弹窗中的完整错误和日志路径；程序以非零状态退出。若两处日志都无法写入，弹窗会报告写入错误 |

## 许可证

本项目采用 Apache License 2.0，详见 [LICENSE](../../LICENSE)。
