# Component Inventory — any_transcribe

コンポーネントはコード上の論理的な構成要素である(デプロイ単位ではない)。すべて単一の Rust バイナリ `any-transcribe` と 1 枚の静的 HTML に収まる。見出し名は `reverse-engineering-timestamp.md` の `analyzed.components` と一致させている。健全性: healthy / at-risk / degraded。

## AppBootstrap

- **場所**: `src-tauri/src/main.rs:40-116`(`fn main`)
- **責務**: CLI 分岐、起動時の設定評価、`tauri::Builder` へのプラグイン登録(`main.rs:59-71`)、`setup`(`main.rs:72-94`)、`on_page_load` の初期表示(`main.rs:95-113`)。
- **依存**: `ConfigLoader`, `HotkeyStateMachine`(ハンドラ経由), `TrayMenu`, `OverlayPresenter`, `Recorder`(`AppState` 生成時)。
- **健全性**: healthy。ただし自動起動の差し込み点(プラグイン登録チェーン `main.rs:60-71` と `setup` `main.rs:72-94`)はここに集中する。

## ConfigLoader

- **場所**: `src-tauri/src/config.rs`(63 行)
- **責務**: `.env` を複数経路から読み込み(`config.rs:15-34`)、環境変数から `Config` を構築(`config.rs:44-59`)。ショートカット文字列の取得(`config.rs:61-63`)。
- **依存**: dotenvy、`std::env`。
- **健全性**: at-risk。探索順がカレントディレクトリと実行ファイル位置に依存し、ログイン時起動では HOME 配下の 2 経路のみ有効(`dependencies.md`)。読み込み失敗は `let _ =` で黙殺(`config.rs:16`, `:31`)。

## HotkeyStateMachine

- **場所**: `src-tauri/src/main.rs:146-297`(`on_hotkey`, `finish_if_recording`, `start_recording`, `finish_and_paste`, `cancel_recording`, `set_idle`, `register_escape`, `unregister_escape`)
- **責務**: `Phase::{Idle, Recording, Busy}` の遷移、録音セッション世代管理、録音開始/停止/キャンセルの非同期実行、`Escape` の登録/解除。
- **依存**: `Recorder`, `Transcriber`, `Injector`, `OverlayPresenter`, tauri-plugin-global-shortcut。
- **健全性**: healthy(制約は明文化済み)。ショートカットハンドラ内でプラグインを再入するとデッドロックするため、`on_hotkey` は遷移のみ、実処理と `Escape` 登録/解除は必ず非同期タスク上で行う(`main.rs:146-149`, `main.rs:284-286`)。`finish_and_paste`(`main.rs:214-251`)はネストした `match` が 4 段。

## TrayMenu

- **場所**: `src-tauri/src/main.rs:376-408`(`setup_tray`)
- **責務**: `toggle` / `quit` の 2 項目をもつメニューとテンプレートアイコン(`icons/tray.png`)のトレイを構築し、`on_menu_event`(`main.rs:401-405`)で `id` 文字列一致によりディスパッチ。
- **依存**: `HotkeyStateMachine`(`on_hotkey` を共有)、tauri `tray-icon` feature。
- **健全性**: healthy。自動起動トグルを追加する場合の差し込み点。`on_hotkey` を共有しているため、新しい項目でも重い同期処理をハンドラ内で行わない設計を踏襲する必要がある。

## OverlayPresenter

- **場所**: `src-tauri/src/main.rs:299-374`(`spawn_level_emitter`, `show_status`, `position_window`)
- **責務**: `status` / `level` イベントの発行、オーバーレイウィンドウの表示・自動非表示(`status_gen` で世代管理)、カーソルのあるモニタ下部中央への配置。
- **依存**: tauri ウィンドウ API、`OverlayUI`(イベント契約)。
- **健全性**: healthy。ウィンドウ操作の失敗は `let _ =` で無視。

## Recorder

- **場所**: `src-tauri/src/audio.rs`(253 行)
- **責務**: cpal のストリームを専用スレッドで所有し、`Cmd::{Start, Stop, Cancel}` をチャンネルで受けて録音、ダウンミックス、16 kHz へのリサンプル、WAV 化。入力レベルを `AtomicU32` で公開。無音判定(`SILENCE_PEAK`)と最短録音長(`MIN_SECONDS`)を持つ。
- **依存**: cpal、hound。
- **健全性**: healthy。`Mutex::lock().unwrap()` 2 箇所、`let _ =` 5 箇所。

## Transcriber

- **場所**: `src-tauri/src/transcribe.rs`(55 行)
- **責務**: WAV バイト列を OpenAI `POST /audio/transcriptions` に送り、`text` を返す。エラー本文の整形。
- **依存**: reqwest、serde_json、`ConfigLoader`(`Config`)。
- **健全性**: healthy。

## Injector

- **場所**: `src-tauri/src/inject.rs`(43 行)
- **責務**: arboard でクリップボードにテキストを書き込み、150ms 待ってから enigo で ⌘V(物理キーコード `kVK_ANSI_V`)を合成送出。テキストは意図的にクリップボードへ残す(`inject.rs:5-10`)。
- **依存**: arboard、enigo、macOS アクセシビリティ権限。
- **健全性**: healthy。

## OverlayUI

- **場所**: `ui/index.html`(160 行)
- **責務**: `status` / `level` イベントを受けて状態テキストとレベルバーを描画するだけの受動的 UI(`ui/index.html:156-157`)。Rust への呼び出しは無い。
- **依存**: `window.__TAURI__.event`(`withGlobalTauri: true`)。
- **健全性**: healthy。

## SelfTestCli

- **場所**: `src-tauri/src/main.rs:118-144`(`selftest`)、分岐は `main.rs:41-45`
- **責務**: `--transcribe-file <wav>` で GUI を起動せず `ConfigLoader` → `Transcriber` を通して結果を標準出力へ出す。唯一の動作確認手段(実 API キーとネットワークが必要)。
- **依存**: `ConfigLoader`, `Transcriber`, tokio ランタイム(`main.rs:136` の `expect`)。
- **健全性**: healthy。
