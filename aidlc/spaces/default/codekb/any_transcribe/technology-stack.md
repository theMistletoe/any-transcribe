# Technology Stack — any_transcribe

## Languages and Runtimes

| 言語 / ランタイム | 用途 | 確認済みバージョン |
|---|---|---|
| Rust 2021 edition | アプリ本体(`src-tauri/src/`、全 851 行) | cargo / rustc 1.97.1 |
| JavaScript(ブラウザ内、バンドラなし) | オーバーレイ UI(`ui/index.html`、160 行) | Tauri 同梱 WebView(wry 0.55.1) |
| Node.js / npm | `@tauri-apps/cli` の起動ラッパーのみ | node v22.18.0、npm 10.9.3 |

## Frameworks and Libraries

解決済みバージョンは `src-tauri/Cargo.lock` から、指定は `src-tauri/Cargo.toml`(括弧内)。

| クレート | 解決済み(指定) | 用途 |
|---|---|---|
| tauri | 2.11.5(`"2"`、features `macos-private-api`, `tray-icon`, `image-png`) | アプリ基盤、トレイ、ウィンドウ、イベント |
| tauri-plugin-global-shortcut | 2.3.2(`"2"`) | グローバルホットキー(内部 `global-hotkey` 0.8.0) |
| tauri-runtime / tao / wry | 2.11.3 / 0.35.3 / 0.55.1 | ランタイム、ウィンドウ、WebView(tauri 経由) |
| tray-icon / muda | 0.24.1 / 0.19.3 | トレイアイコンとメニュー(tauri 経由) |
| tokio | 1.53.1(`"1"`、`time`, `macros`, `rt-multi-thread`) | 非同期タスク、スリープ |
| reqwest | 0.13.4(`"0.13"`、`multipart`, `json`) | OpenAI API 呼び出し |
| cpal | 0.18.1(`"0.18"`) | マイク録音 |
| hound | 3.5.1(`"3.5"`) | WAV エンコード |
| arboard | 3.6.1(`"3"`) | クリップボード書き込み |
| enigo | 0.6.1(`"0.6"`) | ⌘V キー合成 |
| dotenvy | 0.15.7(`"0.15"`) | `.env` 読み込み |
| serde / serde_json | 1 / 1.0.151 | JSON ペイロード生成 |
| tauri-build | 2(build-dependency) | ビルドスクリプト(`src-tauri/build.rs:1-3` は `tauri_build::build()` のみ) |
| @tauri-apps/cli | `^2`(npm devDependency) | `tauri dev` / `tauri build` |

自動起動関連クレート(`tauri-plugin-autostart` 等)は**未導入**。

## Build and Packaging

- ビルド経路: `npm run dev|build`(`package.json`)→ `@tauri-apps/cli` → Cargo(`src-tauri/Cargo.toml`)。`ui/` は静的配信(`frontendDist: "../ui"`、`src-tauri/tauri.conf.json:7`)でビルド工程なし。
- リリースプロファイル: `strip = true`、`lto = true`、`codegen-units = 1`(`src-tauri/Cargo.toml:23-26`)。
- バンドル: ターゲット `app` と `dmg`、カテゴリ `Productivity`、`minimumSystemVersion` `12.0`(`src-tauri/tauri.conf.json:38-46`)。署名・公証設定(`signingIdentity` 等)は**無い**。
- 開発ビルドは `src-tauri/target/debug/any-transcribe`、インストール版は `.app` 内 `Contents/MacOS/`。両者で実行ファイルパスが異なる点は自動起動登録方式の設計に影響する(`code-quality-assessment.md` 参照)。

## Platform Configuration

- `src-tauri/tauri.conf.json`: `macOSPrivateApi: true`(:10)、`withGlobalTauri: true`(:11)、CSP `null`(:35)、ウィンドウ `main` 1 枚(:12-33、320x84、`visible: false` で非表示起動、`alwaysOnTop`、`transparent`、`skipTaskbar`、`visibleOnAllWorkspaces`)。
- `src-tauri/Info.plist:5-8`: `NSMicrophoneUsageDescription`、`LSUIElement=true`。
- `src-tauri/capabilities/default.json:5-6`: ウィンドウ `main` に `core:default` のみ。Rust 側からのみプラグインを使うため `global-shortcut` の WebView 権限は不要。

## Development Tooling

テスト、lint 設定、フォーマッタ設定、CI はいずれも存在しない(詳細は `code-quality-assessment.md`)。
