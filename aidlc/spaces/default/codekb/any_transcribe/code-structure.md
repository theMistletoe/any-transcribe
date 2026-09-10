# Code Structure — any_transcribe

## Repository Layout

単一リポジトリ(ワークスペース直下)。アプリに関係するのは以下のみで、`aidlc/`、`.claude/`、`node_modules/`、`src-tauri/target/`(ビルド成果物)は対象外。

```
any_transcribe/
  package.json              npm ラッパー(scripts: dev=tauri dev, build=tauri build)
  README.md                 使い方・セットアップ・.env 変数表・仕組み・CLI(日本語、69 行)
  .env                      ローカル設定(.gitignore:1 で除外。キー名のみ確認、値は未読)
  ui/
    index.html              オーバーレイ UI(160 行、静的 HTML + インライン JS)
  src-tauri/
    Cargo.toml / Cargo.lock 依存定義と解決済みバージョン
    tauri.conf.json         ウィンドウ・バンドル・セキュリティ設定
    Info.plist              NSMicrophoneUsageDescription, LSUIElement
    build.rs                tauri_build::build() のみ
    capabilities/default.json  main ウィンドウに core:default
    icons/                  icon.icns, icon.png, icon_1024.png, tray.png
    gen/schemas/            生成物(.gitignore 対象、未読)
    src/
      main.rs               437 行: エントリ、プラグイン登録、setup、トレイ、状態機械、オーバーレイ制御、CLI セルフテスト
      config.rs              63 行: .env 探索と Config 構築
      audio.rs              253 行: cpal 録音専用スレッド、ダウンミックス・リサンプル・WAV 化
      inject.rs              43 行: クリップボード書き込みと ⌘V 合成
      transcribe.rs          55 行: OpenAI /audio/transcriptions への multipart POST
```

## Module Classification

| ファイル | 分類 | 責務(コンポーネント名は `component-inventory.md` を参照) |
|---|---|---|
| `src-tauri/src/main.rs` | Configuration + Controller + Presentation | `AppBootstrap`, `HotkeyStateMachine`, `TrayMenu`, `OverlayPresenter`, `SelfTestCli` が同居 |
| `src-tauri/src/config.rs` | Configuration | `ConfigLoader` |
| `src-tauri/src/audio.rs` | Service | `Recorder` |
| `src-tauri/src/transcribe.rs` | Service / 外部連携 | `Transcriber` |
| `src-tauri/src/inject.rs` | Service | `Injector` |
| `ui/index.html` | Static UI | `OverlayUI` |

## Entry Points

1. `fn main()`(`src-tauri/src/main.rs:40-116`)
   - `main.rs:41-45`: 引数 `--transcribe-file <wav>` があれば `selftest`(`main.rs:118-144`)に分岐して終了。
   - `main.rs:47-48`: `config::load()` と `config::shortcut_string()` を**起動時に一度だけ**評価。`cfg` は `Result` のまま `AppState.cfg`(`main.rs:31`, `main.rs:80`)に保持され、失敗しても起動は継続。
   - `main.rs:59-71`: `tauri::Builder` にプラグインを登録。登録されるのは `tauri_plugin_global_shortcut` **のみ**。
   - `main.rs:72-94`: `setup` クロージャ。`ActivationPolicy::Accessory`(:73-74)→ `app.manage(AppState{..})`(:76-85)→ `global_shortcut().register(main_shortcut)?`(:87)→ `setup_tray(app)?`(:88)→ カーソルイベント無視(:90-92)。
   - `main.rs:95-113`: `on_page_load` 完了 250ms 後に、設定エラーなら `error`(8 秒)、正常なら `ready`(2.6 秒)をオーバーレイ表示。**ログイン時自動起動でもこの表示は必ず出る**。
2. `ui/index.html:156-157`: `window.__TAURI__.event.listen` で `status` / `level` を受信するのみ(WebView → Rust の呼び出しは無い)。

## Code Patterns

- **状態機械 + 世代カウンタ**: `Phase::{Idle, Recording, Busy}` を `Mutex` で保持し、`session` / `status_gen` の `AtomicU64` で古いタスクの誤発火を防ぐ(`main.rs:26-38`)。
- **ハンドラは遷移のみ、実処理は非同期へ**: ショートカットハンドラはプラグイン内部ロックを保持したまま呼ばれるため、`on_hotkey`(`main.rs:150-172`)は状態遷移だけ行い、録音開始・停止・`Escape` の登録/解除は `tauri::async_runtime::spawn` に逃がす(`main.rs:146-149`, `main.rs:284-286`)。
- **専用スレッド + チャンネル**: cpal の `Stream` は `!Send` のため、`Recorder` は専用スレッドが所有し `Cmd::{Start, Stop, Cancel}` をチャンネルで指示する(`audio.rs:14-25`)。
- **エラーは `Result<_, String>` の日本語メッセージ**で境界を越え、最終的にオーバーレイ表示される。
- **設定は環境変数のみ**: `Config` は `std::env::var` から構築され、ファイル形式の設定は `.env` に限られる。
