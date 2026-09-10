# Business Overview — any_transcribe

## Purpose

AnyTranscribe(バンドル識別子 `com.motoaki.anytranscribe`、`src-tauri/tauri.conf.json:5`)は、macOS のメニューバーに常駐する個人向け音声入力ツールである。グローバルホットキー(既定 `Shift+Cmd+Space`、`src-tauri/src/config.rs:61-63`)で録音を開始・停止し、録音した音声を OpenAI の書き起こし API に送り、返ってきたテキストをその時点でアクティブなアプリケーションへクリップボード経由で貼り付ける。Dock には表示されず(`LSUIElement=true`、`src-tauri/Info.plist:5-8`)、状態は画面下部の小さなオーバーレイに一時表示される。

## Key Functionality

| 機能 | 概要 | 主な実装箇所 |
|---|---|---|
| ホットキー録音トグル | 押下ごとに `Idle → Recording → Busy → Idle` を遷移 | `src-tauri/src/main.rs:150-172` |
| 録音中の `Escape` キャンセル | 録音中のみ `Escape` を登録し、押下で破棄 | `src-tauri/src/main.rs:287-297` |
| 書き起こし | OpenAI `POST /audio/transcriptions` を multipart で呼ぶ | `src-tauri/src/transcribe.rs:26-33` |
| 自動貼り付け | クリップボードへ書き込み後 ⌘V を合成送出 | `src-tauri/src/inject.rs` |
| オーバーレイ表示 | `ready` / `recording` / `transcribing` / `done` / `error` を表示 | `src-tauri/src/main.rs:338`, `ui/index.html` |
| トレイメニュー | 「録音の開始/停止」「終了」の 2 項目 | `src-tauri/src/main.rs:376-408` |
| CLI セルフテスト | `--transcribe-file <wav>` で GUI なしに書き起こしを確認 | `src-tauri/src/main.rs:41-45, 118-144` |

## Users and Operating Context

- 利用者は開発者本人を含む個人ユーザー。配布形態は `.app` / `.dmg`(`src-tauri/tauri.conf.json:40-45`)で、`minimumSystemVersion` は `12.0`。
- 設定は `.env` ファイルまたは実環境変数から読む(`OPENAI_API_KEY` 必須、詳細は `dependencies.md` の設定探索順を参照)。API キーはユーザー自身が用意する。
- 必要な macOS 権限はマイクとアクセシビリティ(⌘V 合成のため)。README(日本語、69 行)がセットアップと権限付与を案内している。

## Intent Context: ログイン時自動起動

アクティブな意図「ログイン時に自動起動したい」(`260910-login-autostart`)に対して、現状のコードベースには自動起動の仕組みが**存在しない**。`tauri-plugin-autostart` は `Cargo.toml` / `Cargo.lock` のどちらにも無く、`LaunchAgent` / `SMAppService` / `LoginItem` への参照もソース・設定・README のいずれにも無い(grep 0 件)。意図の実現は新規追加となり、差し込み点と制約は `architecture.md` の「Intent-Relevant Insertion Points」と `code-quality-assessment.md` の「Technical Debt」に集約している。
