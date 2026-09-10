# Security Test Instructions — ログイン時の自動起動

## 方針

テスト戦略は Minimal で、認証・認可・ネットワーク面の変更はない。セキュリティ上の確認対象は NFR4（API キーの扱いを変えない、権限昇格や追加のシステム権限を必要としない）と、依存の追加（`auto-launch 0.5.0` と推移依存 4 件）に限る。

## 確認項目

1. **秘密情報の混入**: `git diff` と新規ファイルに API キーやトークンが含まれないこと。`.env` は `.gitignore` 対象のままであること
2. **書き込み先の限定**: 自動起動の登録が書き込むのは `~/Library/LaunchAgents/AnyTranscribe.plist` のみで、`/Library/LaunchAgents`、`/Library/LaunchDaemons`、システム領域には触れないこと（コード上の `set_use_launch_agent(true)` と実機確認の plist パスで確認）
3. **権限**: 登録・解除に `sudo`、Automation（AppleScript）権限、追加の entitlement を要求しないこと。`src-tauri/Info.plist` と `tauri.conf.json` に変更がないこと
4. **依存の脆弱性**: `cargo audit` が導入されていれば `cargo audit --file src-tauri/Cargo.lock` を実行する。未導入の場合はその旨を記録し、追加されたクレート（`auto-launch 0.5.0`、`dirs 4.0.0`、`dirs-sys 0.3.7`、`redox_users 0.4.6`、`winreg 0.10.1`）を crates.io の advisory で目視確認する
5. **plist の内容**: 生成された plist の `ProgramArguments` がインストール版 .app 内のバイナリを指し、余計な引数や環境変数を含まないこと

## 記録

結果は `test-results.md` の Target Verification Matrix（NFR4 の行）と Security の節に記録する。
