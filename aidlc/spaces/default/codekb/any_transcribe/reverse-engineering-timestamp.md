# Reverse Engineering Timestamp — any_transcribe

## Run Record

- **実施日**: 2026-09-10
- **コミット**: `0ff068d2c0da9817f77db11ceb863188b1c9d717`(HEAD、"init aidlc"、ブランチ `main`)
- **リポジトリ**: `/Users/motoakitanaka/Desktop/any_transcribe`(ワークスペース直下、リポジトリ識別子 `any_transcribe`)
- **スキャン種別**: 初回フルスキャン(既存 CodeKB なし、store 判定 NO_STORE)
- **アクティブな意図**: 「ログイン時に自動起動したい」(`260910-login-autostart`)
- **深さ**: Minimal(自動起動に関わる箇所を優先して file:line 付きで記録)
- **担当**: developer-agent(スキャン)→ architect-agent(統合、本 9 アーティファクト)

## Coverage Notes

- アプリ本体のソース(`src-tauri/src/` 全 5 ファイル、`ui/index.html`)、設定(`src-tauri/tauri.conf.json`, `Cargo.toml`, `Info.plist`, `build.rs`, `capabilities/default.json`)、ルート直下(`package.json`, `README.md`, `.gitignore`, `.env` のキー名のみ)を全行読了。
- `src-tauri/Cargo.lock` は主要クレートの解決済みバージョンのみ抽出、`src-tauri/gen/schemas/` は生成物のトップレベルのみ、`src-tauri/icons/` はファイル名のみ。`package-lock.json`, `.mcp.json` は未読または冒頭のみ。
- 除外: `aidlc/`, `.claude/`, `.git/`, `node_modules/`, `src-tauri/target/`。

## Scope of Analysis

```yaml
scope_version: 1
kind: full
intent: 260910-login-autostart
fingerprint: d7e3174ac17b0a831413f5f4b450944c99c185cd
analyzed:
  paths:
    - ./
    - src-tauri/src/
    - src-tauri/capabilities/
    - ui/
  components:
    - AppBootstrap
    - ConfigLoader
    - HotkeyStateMachine
    - TrayMenu
    - OverlayPresenter
    - Recorder
    - Transcriber
    - Injector
    - OverlayUI
    - SelfTestCli
shallow:
  paths:
    - src-tauri/Cargo.lock
    - src-tauri/gen/schemas/
    - src-tauri/icons/
    - package-lock.json
```
