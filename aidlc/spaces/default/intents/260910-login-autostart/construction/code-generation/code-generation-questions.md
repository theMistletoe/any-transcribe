# Code Generation — 確認事項

## Plan Approval

`code-generation-plan.md`（埋め込みの Testing Contract を含む）と `unit-test-instructions.md` の内容で実装を始めてよいか確認します。

- 実現方式: `auto-launch` クレートの LaunchAgent 方式（ADR-1）
- 変更範囲: `Cargo.toml`、新規 `src-tauri/src/autostart.rs`、`main.rs`（CLI フラグと setup 内の登録呼び出し）、README
- テスト: `autostart.rs` に要件駆動のユニットテスト 7 件。実行コマンドは `cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::`

Approve this exact Code Generation plan?

[Approval Fingerprint]: sha256:8b8d0d3a275ca31f1e37a8fa049c6c707eac2a3cdabefb44c4d9c7700483b089

- Approve Plan
- Request Changes

[Answer]: Approve Plan
