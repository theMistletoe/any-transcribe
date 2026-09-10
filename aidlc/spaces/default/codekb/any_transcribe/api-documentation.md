# API Documentation — any_transcribe

## External APIs (Outbound)

| API | 場所 | 詳細 |
|---|---|---|
| OpenAI 音声書き起こし | `src-tauri/src/transcribe.rs:26-33` | `POST {OPENAI_BASE_URL}/audio/transcriptions`(既定 `https://api.openai.com/v1`)。Bearer 認証。multipart フィールド: `model`(既定 `gpt-4o-transcribe`)、`file`(`audio.wav`, 16 kHz mono WAV)、任意 `language`、任意 `prompt`。接続 20 秒・全体 300 秒タイムアウト。応答は `text` フィールドのみ利用(`transcribe.rs:49-54`)。エラー時は `error.message` を最大 200 文字で整形。 |

これが唯一のネットワーク呼び出しである。受信側 HTTP エンドポイントは存在しない。

## Internal Interfaces

### Tauri イベント(Rust → WebView)

| イベント | 発行箇所 | ペイロード | 周期 |
|---|---|---|---|
| `status` | `src-tauri/src/main.rs:338`(`show_status`) | `{ state, message }`(`state` は `ready` / `recording` / `transcribing` / `done` / `error`) | 状態変化時 |
| `level` | `src-tauri/src/main.rs:320`(`spawn_level_emitter`) | `{ level, elapsed }` | 録音中 120ms ごと |

Tauri コマンド(`#[tauri::command]`)は **0 件**。WebView → Rust の呼び出しは存在せず、`ui/index.html:156-157` はイベント受信のみ。したがって `src-tauri/capabilities/default.json:6` は `core:default` のままで足りる。

### グローバルショートカット

| ショートカット | 登録箇所 | 動作 |
|---|---|---|
| メイン(既定 `Shift+Cmd+Space`、`ANY_TRANSCRIBE_SHORTCUT` で変更可) | `src-tauri/src/main.rs:87`(ハンドラは `main.rs:60-71`) | 押下で `on_hotkey` |
| `Escape` | `src-tauri/src/main.rs:288`(録音中のみ `on_shortcut` で登録、`main.rs:296` で解除) | 録音キャンセル |

### トレイメニュー

`src-tauri/src/main.rs:381-388` で構築、`on_menu_event`(`main.rs:401-405`)は `event.id()` の文字列一致でディスパッチ。

| id | 表示 | 動作 |
|---|---|---|
| `toggle` | 「録音の開始/停止(<ショートカット表示>)」 | `on_hotkey(app)` |
| `quit` | 「終了」 | `app.exit(0)` |

`CheckMenuItem` は未使用。自動起動の ON/OFF をトレイに置く場合はここが差し込み点になる。

### CLI

| 引数 | 場所 | 動作 |
|---|---|---|
| `--transcribe-file <path>` | `src-tauri/src/main.rs:41-45` → `selftest`(`main.rs:118-144`) | GUI なしで WAV を書き起こし、結果を標準出力へ。失敗時は終了コード 1 |

## Configuration Contract

設定は環境変数(および `.env`)のみ。読み込み順と自動起動時の有効経路は `dependencies.md` の「Configuration Inputs」を参照。

| 変数 | 必須 | 既定値 | 読み取り箇所 |
|---|---|---|---|
| `OPENAI_API_KEY`(代替 `OPEN_AI_API_KEY`) | 必須 | なし(無ければエラー文言を保持) | `src-tauri/src/config.rs:46-50` |
| `OPENAI_TRANSCRIBE_MODEL` | 任意 | `gpt-4o-transcribe` | `config.rs:54` |
| `OPENAI_TRANSCRIBE_LANGUAGE` | 任意 | なし | `config.rs:55` |
| `OPENAI_TRANSCRIBE_PROMPT` | 任意 | なし | `config.rs:56` |
| `OPENAI_BASE_URL` | 任意 | `https://api.openai.com/v1` | `config.rs:57` |
| `ANY_TRANSCRIBE_SHORTCUT` | 任意 | `Shift+Cmd+Space` | `config.rs:61-63` |
