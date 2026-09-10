# Dependencies — any_transcribe

## External Dependencies

クレートの一覧とバージョンは `technology-stack.md` に一度だけ記録している。ここでは境界ごとの依存関係を扱う。

| 境界 | 依存先 | 利用コンポーネント | 障害時の挙動 |
|---|---|---|---|
| ネットワーク | OpenAI `POST /audio/transcriptions`(`OPENAI_BASE_URL` で差し替え可) | `Transcriber` | `Result::Err` を返し、`error` オーバーレイに 6 秒表示。リトライなし |
| OS(音声) | CoreAudio(cpal 経由)、マイク権限 | `Recorder` | 開始失敗は `error` 表示、無音は `SILENCE_PEAK` で検出しエラー化 |
| OS(入力) | クリップボード(arboard)、キー合成(enigo)、アクセシビリティ権限 | `Injector` | 貼り付け失敗時もテキストはクリップボードに残り、手動 ⌘V を案内 |
| OS(ホットキー) | tauri-plugin-global-shortcut(`global-hotkey`) | `AppBootstrap`, `HotkeyStateMachine` | 起動時 `register` 失敗は `setup` の `?` で起動失敗。`Escape` 登録/解除の失敗は `let _ =` で無視 |
| OS(トレイ / ウィンドウ) | tauri `tray-icon`、tao / wry | `TrayMenu`, `OverlayPresenter`, `OverlayUI` | トレイ構築失敗は起動失敗。ウィンドウ操作の失敗は無視 |
| ビルド | `@tauri-apps/cli`(npm)、Cargo、Xcode ツールチェーン | 全体 | 手元ビルドのみ、CI なし |

自動起動に関する外部依存(`tauri-plugin-autostart`、LaunchAgent、`SMAppService`)は**現状ゼロ**。

## Internal Dependencies

コンポーネント間の依存(矢印は「利用する」方向)。循環は無い。

```
AppBootstrap -> ConfigLoader
AppBootstrap -> TrayMenu
AppBootstrap -> OverlayPresenter
AppBootstrap -> HotkeyStateMachine   (global-shortcut handler)
TrayMenu     -> HotkeyStateMachine   (on_hotkey shared)
HotkeyStateMachine -> Recorder
HotkeyStateMachine -> Transcriber
HotkeyStateMachine -> Injector
HotkeyStateMachine -> OverlayPresenter
OverlayPresenter   -> OverlayUI      (status / level events)
SelfTestCli  -> ConfigLoader
SelfTestCli  -> Transcriber
Transcriber  -> ConfigLoader         (Config struct)
```

`main.rs` 内の 5 コンポーネント(`AppBootstrap`, `HotkeyStateMachine`, `TrayMenu`, `OverlayPresenter`, `SelfTestCli`)は同一ファイルで `AppState` を共有しており、ファイル境界としては分離されていない。

## Configuration Inputs

`ConfigLoader`(`src-tauri/src/config.rs:15-34`)の `.env` 探索順は次のとおり。dotenvy は既に設定済みの変数を上書きしないため、**実環境変数 > 先に読まれたファイル**の優先順になる(`config.rs:12-14` のコメントどおり)。

| 順 | 経路 | 通常起動(ターミナル / `npm run dev`) | ログイン時自動起動 |
|---|---|---|---|
| (1) | `dotenvy::dotenv()`: カレントディレクトリから親を遡って `.env` | 有効(リポジトリ直下の `.env` が当たる) | **無効**(作業ディレクトリが `/` 等になる) |
| (2) | 実行ファイル隣の `.env`(`current_exe().parent()`) | debug バイナリ隣に置けば有効 | **無効**(`.app/Contents/MacOS/` に `.env` は無い) |
| (3) | `$HOME/.config/anytranscribe/.env` | 有効 | **有効**(README:24-28 が案内する経路) |
| (4) | `$HOME/.anytranscribe.env` | 有効 | **有効** |

- `$HOME` が未設定なら (3)(4) もスキップされる(`config.rs:24`)。
- 設定は `main.rs:47-48` で**起動時に一度だけ**評価される。自動起動後に `.env` を置いても再起動まで反映されず、エラー時も常駐は継続してホットキー押下ごとにエラーを表示する(`main.rs:155-160`)。
- リポジトリ直下の `.env` は非標準キー名 `OPEN_AI_API_KEY` を使っている(`config.rs:46-47` が両名に対応)。(3) へコピーする際も同じ名前のまま運用される。
- `.env` の読み込み失敗(パースエラー等)は `config.rs:16` / `:31` で黙殺されるため、自動起動時の設定トラブルは「キーが見つからない」以外の原因が表面化しない。

## Runtime Environment Requirements

- macOS 12.0 以上(`src-tauri/tauri.conf.json:44`)。
- マイク権限(`NSMicrophoneUsageDescription`)とアクセシビリティ権限(⌘V 合成)。
- 有効な OpenAI API キーと外部ネットワーク到達性。
