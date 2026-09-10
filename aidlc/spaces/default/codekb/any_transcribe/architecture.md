# Architecture — any_transcribe

## System Overview

AnyTranscribe は単一プロセスの macOS メニューバー常駐アプリ(Tauri v2)である。Rust 側がすべての制御と処理を担い、WebView は状態表示専用の受動的オーバーレイに徹する。サーバー、データベース、永続化層は存在せず、外部連携は OpenAI 書き起こし API への HTTP 呼び出し 1 本のみ。設定は環境変数(`.env`)から起動時に一度だけ読み込む。

## Architectural Style

**単一バイナリのイベント駆動モノリス**(証拠: `src-tauri/Cargo.toml` は 1 パッケージ、`tauri.conf.json` はウィンドウ 1 枚、Tauri コマンド 0 件)。

- **入力イベント**: グローバルショートカット(`src-tauri/src/main.rs:60-71`)とトレイメニュー(`main.rs:401-405`)が同じ `on_hotkey` に集約される。
- **状態機械**: `Phase::{Idle, Recording, Busy}` を中心に、ハンドラは遷移だけを行い、実処理は `tauri::async_runtime::spawn` 上で実行する(`main.rs:146-149`)。
- **専用スレッド**: 録音は cpal の `!Send` ストリームを所有する専用スレッドにチャンネルで指示する(`audio.rs:20-21`)。
- **出力**: Rust → WebView の `status` / `level` イベント(`api-documentation.md`)と、アクティブアプリへのクリップボード貼り付け。

コンポーネント一覧と健全性は `component-inventory.md`、依存の向きは `dependencies.md` に一度だけ記録している。

## Component Relationships

```mermaid
flowchart LR
    subgraph rust["any-transcribe (Rust binary)"]
        AB[AppBootstrap]
        CL[ConfigLoader]
        HSM[HotkeyStateMachine]
        TM[TrayMenu]
        OP[OverlayPresenter]
        REC[Recorder]
        TR[Transcriber]
        INJ[Injector]
        STC[SelfTestCli]
    end
    UI[OverlayUI]
    OAI[(OpenAI API)]
    APP[Active app]

    AB --> CL
    AB --> TM
    AB --> OP
    AB -->|shortcut handler| HSM
    TM -->|on_hotkey| HSM
    HSM --> REC
    HSM --> TR
    HSM --> INJ
    HSM --> OP
    OP -->|status / level events| UI
    TR -->|POST /audio/transcriptions| OAI
    INJ -->|clipboard + Cmd-V| APP
    STC --> CL
    STC --> TR
```

<!-- Text fallback: AppBootstrap wires ConfigLoader, TrayMenu, OverlayPresenter and the global-shortcut handler that enters HotkeyStateMachine; TrayMenu also enters HotkeyStateMachine via on_hotkey. HotkeyStateMachine drives Recorder, Transcriber, Injector and OverlayPresenter. OverlayPresenter emits status/level events to OverlayUI. Transcriber calls the OpenAI API; Injector pastes into the active app. SelfTestCli uses ConfigLoader and Transcriber without the GUI. -->

## Interaction Diagrams

### 業務トランザクション: ホットキー → 録音 → 書き起こし → 貼り付け

```mermaid
sequenceDiagram
    participant U as User
    participant GS as GlobalShortcutPlugin
    participant HSM as HotkeyStateMachine
    participant REC as Recorder
    participant OP as OverlayPresenter
    participant TR as Transcriber
    participant OAI as OpenAI API
    participant INJ as Injector
    participant APP as Active app

    U->>GS: press Shift+Cmd+Space
    GS->>HSM: on_hotkey (Idle)
    Note over HSM: phase Idle -> Busy, spawn start_recording
    HSM->>REC: start (spawn_blocking)
    REC-->>HSM: Ok
    Note over HSM: phase Busy -> Recording, register Escape
    HSM->>OP: show_status recording
    loop every 120ms
        OP->>OP: emit level {level, elapsed}
    end
    U->>GS: press Shift+Cmd+Space
    GS->>HSM: on_hotkey (Recording)
    Note over HSM: phase Recording -> Busy, spawn finish_and_paste
    HSM->>OP: show_status transcribing
    HSM->>REC: stop -> WAV bytes
    HSM->>TR: transcribe(cfg, wav)
    TR->>OAI: POST /audio/transcriptions (multipart)
    OAI-->>TR: { text }
    TR-->>HSM: text
    HSM->>INJ: paste_text(text) (spawn_blocking)
    INJ->>APP: clipboard set + Cmd-V
    INJ-->>HSM: Ok
    HSM->>OP: show_status done (1.6s)
    Note over HSM: set_idle -> phase Idle
```

<!-- Text fallback: (1) User presses the main shortcut; the plugin handler calls on_hotkey while Idle, which moves phase to Busy and spawns start_recording. (2) Recorder.start runs on a blocking thread; on success phase becomes Recording, Escape is registered and OverlayPresenter shows "recording"; a level emitter sends level events every 120ms. (3) User presses the shortcut again; on_hotkey while Recording moves phase to Busy and spawns finish_and_paste. (4) Escape is unregistered, Recorder.stop returns WAV bytes, Transcriber POSTs them to OpenAI and returns text. (5) Injector writes the text to the clipboard and sends Cmd-V to the active app. (6) OverlayPresenter shows "done" for 1.6s, then set_idle returns phase to Idle. Any error on the path shows an "error" overlay for 6s and returns to Idle. -->

ソース: `src-tauri/src/main.rs:150-172`(`on_hotkey`)、`:184-212`(`start_recording`)、`:214-251`(`finish_and_paste`)、`:299-326`(`spawn_level_emitter`)、`src-tauri/src/transcribe.rs`、`src-tauri/src/inject.rs`。録音中は `Escape` でキャンセル(`main.rs:253-274`)、`MAX_SECONDS` 超過で自動確定(`main.rs:174-182`)。

### 起動シーケンス(ログイン時自動起動で通る経路)

```mermaid
sequenceDiagram
    participant OS as macOS
    participant AB as AppBootstrap
    participant CL as ConfigLoader
    participant GS as GlobalShortcutPlugin
    participant TM as TrayMenu
    participant OP as OverlayPresenter

    OS->>AB: launch any-transcribe (no args)
    AB->>CL: config::load() once
    CL-->>AB: Result<Config, String>
    AB->>GS: register plugin (only plugin)
    Note over AB: setup: ActivationPolicy::Accessory, manage AppState
    AB->>GS: register main shortcut
    AB->>TM: setup_tray (toggle, quit)
    Note over AB: on_page_load + 250ms
    alt config Err
        AB->>OP: show_status error (8s)
    else config Ok
        AB->>OP: show_status ready (2.6s)
    end
```

<!-- Text fallback: macOS launches the binary without arguments. AppBootstrap evaluates config::load() exactly once and stores the Result in AppState. It registers the global-shortcut plugin (the only plugin), then in setup sets ActivationPolicy::Accessory, manages AppState, registers the main shortcut and builds the tray with toggle and quit items. 250ms after the page loads it shows an error overlay for 8s when config failed, otherwise a ready overlay for 2.6s. Both overlays appear on a login-time start as well. -->

## Data Flow

1. **設定**: `.env` / 環境変数 → `Config`(起動時一度のみ、`main.rs:47-48`)。ログイン時起動では HOME 配下の 2 経路のみ有効(`dependencies.md` の「Configuration Inputs」)。
2. **音声**: マイク → cpal ストリーム(専用スレッド) → f32 サンプル → ダウンミックス・16 kHz リサンプル → WAV バイト列(メモリ上、ファイル化しない)。
3. **テキスト**: WAV → OpenAI(multipart)→ `text` → クリップボード → ⌘V でアクティブアプリへ。書き起こしテキストは意図的にクリップボードに残る(`inject.rs:5-10`)。
4. **表示**: `show_status` → `status` イベント → `OverlayUI`。永続化される状態は無い。

## Key Design Decisions (Observed)

| 決定 | 根拠(コード) | 含意 |
|---|---|---|
| ハンドラは遷移のみ、実処理は非同期 | `main.rs:146-149`, `main.rs:284-286` | ショートカットプラグインはハンドラ呼び出し中に内部ロックを保持するため、同期で `register` / `unregister` / `on_shortcut` を呼ぶとデッドロックする。トレイの `on_menu_event` も `on_hotkey` を共有しており、**新しいトレイ項目でも同じ規約を踏襲する** |
| 設定失敗でも常駐継続 | `main.rs:31`, `:80`, `:101-105`, `:155-160` | 自動起動時に設定が無くてもプロセスは残り、オーバーレイでエラーを繰り返し表示する |
| WebView からの呼び出しゼロ | `ui/index.html:156-157`、Tauri コマンド 0 件 | 機能追加を Rust 側だけで完結させれば `capabilities/default.json` を変更する必要がない |
| Accessory ポリシー + `LSUIElement` | `main.rs:73-74`, `Info.plist:5-8` | Dock 非表示。ログイン項目としてもウィンドウを持たない挙動が前提 |
| クリップボードを復元しない | `inject.rs:5-10` | 非テキスト内容の復元不完全性とタイミング競合を避ける仕様判断 |

## Intent-Relevant Insertion Points (ログイン時自動起動)

現状、自動起動機構は存在しない(`business-overview.md`)。追加時の差し込み点は 3 箇所に集約される。

| 差し込み点 | 場所 | 備考 |
|---|---|---|
| プラグイン登録チェーン | `src-tauri/src/main.rs:60-71` | `tauri_plugin_global_shortcut` の後に `.plugin(...)` を連ねる形 |
| `setup` クロージャ | `src-tauri/src/main.rs:72-94` | `app.manage` の後、`setup_tray` の前後で初期化・状態反映が可能 |
| トレイメニュー | `src-tauri/src/main.rs:376-408`(`on_menu_event` は `:401-405`) | `id` 文字列一致でディスパッチ。`CheckMenuItem` は未使用。ハンドラ内で重い同期処理・プラグイン再入をしない規約を踏襲すること |

設計時に確認すべき制約:
- 登録が実行ファイルパスに基づく方式の場合、`npm run dev`(`src-tauri/target/debug/any-transcribe`)で登録すると誤った経路が残る。インストール済み `.app`(`com.motoaki.anytranscribe`)を前提にすること。
- `minimumSystemVersion` は `12.0`。採用する macOS ログイン項目 API によっては下限が変わりうる。
- 署名・公証設定が無い(`tauri.conf.json:38-46`)。ログイン項目の表示名や許可ダイアログの挙動に影響しうる。
- 起動直後のオーバーレイ表示(`main.rs:95-113`)はログイン時にも必ず出る。

## Improvement Opportunities

- `main.rs`(437 行)に 5 コンポーネントが同居しており、トレイやブートストラップをモジュール分割すると自動起動の追加で肥大化するのを防げる。
- `.env` 探索経路の記録(どこを探してどこが当たったか)があれば、自動起動時の設定トラブルを切り分けやすい(`config.rs:16`, `:31` は失敗を黙殺)。
- 回帰保護がゼロ(`code-quality-assessment.md`)。少なくとも `ConfigLoader` と `prettify` / ショートカット解釈は純粋関数としてユニットテスト可能。
