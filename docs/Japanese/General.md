# 日本語

| [概要](#概要) | [機能](#機能) | [ビルドと実行](#ビルドと実行) | [実行時ファイル](#実行時ファイル) | [使い方](#使い方) | [トラブルシューティング](#トラブルシューティング) | [ライセンス](#ライセンス) |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|

---

## 概要

`GabeSharpie` は Rust + Slint で開発された Windows 向けデスクトップツールです。ローカルの Steam `appcache/appinfo.vdf` にあるアプリケーションのメタデータを表示・編集します。画面の対応言語は英語と簡体字中国語で、起動時はシステムの言語から選択されます。

## 機能

| 機能 | 説明 |
| --- | --- |
| アプリ一覧 | 名前で検索し、All / Program / DLC で絞り込み |
| メタデータ編集 | 名前、ソート用タイトル、開発元、パブリッシャー、初回発売日、Steam 発売日を編集し、メモリ上のデータと変更マークを即時更新 |
| Steam 読み書き | Steam データの再読み込みと `appinfo.vdf` への保存 |
| ローカルスナップショット | 現在の全一覧とメタデータを保存し、アプリ ID で照合してメモリに適用 |
| バックアップと復元 | 保存前に `.bak` を作成し、取り消し操作で復元 |
| 変更記録 | Steam への保存時に `modifications.json` を書き込み、次回起動時に再適用 |

## ビルドと実行

### 必要環境

- Windows。
- `cargo` を含み、Rust edition 2024 に対応する Rust ツールチェーン。
- `appcache/appinfo.vdf` が存在するローカルの Steam インストール。

リポジトリのルートで実行します。

```powershell
cargo run --release
```

既定の Steam ディレクトリは `C:\Program Files (x86)\Steam` です。別の場所にインストールしている場合、起動前に Steam のルートディレクトリを指定します。

```powershell
$env:STEAM_PATH = "D:\Your\Steam\Path"
cargo run --release
```

### リリースビルド

```powershell
cargo build --release
```

出力先は `target/release/GabeSharpie.exe` です。配布時には `crates/core/assets/lang/` を実行ファイルと同じ場所の `assets/lang/` にコピーしてください。ビルドスクリプトはリソースのコピーや設定ファイルの生成を行いません。

言語リソースは実行ファイルの隣から優先的に読み込みます。そのディレクトリがない場合は、コンパイル時に記録された core crate のソース内リソースディレクトリを使用します。`lang.toml` があっても起動時に JSON リソースを読むため、配布物にも必要です。

### 開発時のチェック

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

## 実行時ファイル

`config/` と `backups/` は `%LOCALAPPDATA%\RoeyQian\GabeSharpie\` 配下にあります。バックアップは Steam キャッシュのパスのハッシュごとに分かれます。`lang.toml` と `assets/` は実行ファイルの隣にあります。新しい保存先にファイルがない場合、設定は起動時に、バックアップは復元時に旧保存先からコピーし、元のファイルは残します。

| パス | 用途 |
| --- | --- |
| `config/base.toml` | ウィンドウのサイズ、位置、全画面状態、左パネルの幅 |
| `config/steam.toml` | アプリ一覧とメタデータのローカルスナップショット |
| `lang.toml` | JSON リソースから初期化する英語・中国語の言語カタログ |
| `assets/lang/en.json`、`assets/lang/zh.json` | 起動時に読む言語の既定値 |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\modifications.json` | Steam への保存時に記録する変更前後のメタデータ。起動時に再適用 |
| `<Steamディレクトリ>\appcache\appinfo.vdf` | Steam メタデータの元ファイル |
| `backups/<hash>/appinfo.vdf.bak`、`backups/<hash>/GabeSharpie.v42.bak` | 直近の保存前のバックアップ |
| `%LOCALAPPDATA%\RoeyQian\GabeSharpie\logs\startup.log` | 致命的エラーを追記するログ |
| `%TEMP%\GabeSharpie\startup.log` | 通常のログに書き込めない場合の代替先 |

起動時に `config/base.toml`、`config/steam.toml`、`lang.toml` がなければ作成します。これらの TOML が読み込めない場合や形式が不正な場合は既定値で上書きします。必要なカスタマイズは別途バックアップしてください。実行ファイルのディレクトリへの書き込み権限が必要です。

## 使い方

### Steam メタデータの編集

1. Steam を終了し、ツールを起動します。
2. `Load from Steam` をクリックして現在のディスク上のデータを読み込みます。
3. 名前や分類でアプリを探し、アプリ ID を確認します。
4. 右側で名前、ソート用タイトル、開発元、パブリッシャー、日付を編集します。この時点ではメモリだけが更新されます。
5. 対象と各項目を確認し、`Save to Steam` でファイルと変更記録を保存します。
6. 直近の保存前のファイルに戻す場合は `Undo Modifications` をクリックします。

名前の編集は簡体字中国語のローカライズ名にも反映されます。開発元とパブリッシャーは対応する関連情報にも書き込まれます。日付は `2026-05-04` のように `YYYY-MM-DD` 形式で入力してください。解析できない日付は無視されます。

### ローカルスナップショット

1. `Save to Local` をクリックして、現在の全アプリ一覧とメタデータを `config/steam.toml` に保存します。検索や分類の絞り込みには影響されません。
2. 適用前に、必ず `Load from Steam`、次に `Load from Local` の順にクリックします。
3. アプリ ID、名前、各項目を確認してから `Save to Steam` で保存します。

スナップショットはアプリ ID で照合し、現在のデータに存在する ID だけを処理します。一致するアプリのメタデータ全体を置き換え、変更済みとしてマークします。フォームの項目だけをマージする処理ではありません。古いスナップショットは Steam による更新を上書きする可能性があるため、先に最新の Steam データを読み込み、適用結果を確認してください。

### バックアップと変更記録

- 保存のたびに `.bak` を上書きし、直近の保存前のファイルだけを保持します。重要な元ファイルは別途保存してください。
- `Undo Modifications` はバックアップ全体を復元して再読み込みし、変更マークと変更記録を消去します。項目単位の取り消しではありません。
- 即時編集やスナップショットの読み込みはメモリだけを更新し、`modifications.json` には直ちに書き込みません。終了前にローカルまたは Steam に保存してください。
- 起動時には既存の変更記録を再適用します。`Load from Steam` はディスクから再読み込みしますが、既存の変更マークと記録は消去しません。

## トラブルシューティング

| 問題 | 対処 |
| --- | --- |
| `appinfo.vdf` が見つからない | Steam がファイルを生成済みか確認し、`STEAM_PATH` に Steam のルートを指定 |
| 言語リソースがない | 実行ファイルの隣の `assets/lang/en.json` と `assets/lang/zh.json` を確認 |
| スナップショット適用結果が不自然 | `Load from Steam`、`Load from Local` の順に実行し、ID とスナップショットの古さを確認してから保存 |
| 保存に失敗する | Steam を終了し、書き込み権限と空き容量を確認 |
| 日付が反映されない | 有効な `YYYY-MM-DD` 形式の日付を入力 |
| 復元に失敗する | Local AppData の `backups/` 内に対応するバックアップがあるか確認 |
| 起動時や実行時の致命的エラー | ダイアログのエラー詳細とログの場所を確認。終了コードは非ゼロです。両方のログに書き込めない場合は、そのエラーも表示します |

## ライセンス

本プロジェクトは Apache License 2.0 で公開されています。[LICENSE](../../LICENSE) を参照してください。
