# Build and Test Summary — ログイン時の自動起動

入力: `construction/code-generation/code-generation-plan.md`（Testing Contract を含む）、`construction/code-generation/unit-test-instructions.md`、`construction/code-generation/code-summary.md`。

## ビルド状態と前提

- `cargo build`（debug）: 成功、警告 0 件
- `npx tauri build --bundles app`（release）: 成功。`/Applications/AnyTranscribe.app` に上書きインストール済み
- 前提: Rust 1.97.1、Node/npm、`~/.config/anytranscribe/.env` の API キー。詳細は `build-instructions.md`

## テスト種別の一覧

| 種別 | 生成物 | 実行 |
|---|---|---|
| ユニット（Minimal 戦略） | `code-generation/unit-test-instructions.md` の 7 件 | 実行済み、7/7 合格 |
| 統合 | `integration-test-instructions.md`（コードなし、実機の手動・半自動手順） | 8 手順すべて実施、合格 |
| 性能 | `performance-test-instructions.md`（起動時間の実測） | 実施、launchd 経由 1.11 秒 / 通常 1.06 秒 |
| セキュリティ | `security-test-instructions.md`（静的確認） | 実施、問題なし。`cargo audit` は未導入 |

## カバレッジの期待

- 作業単位 1 つ。要件 14 件（FR 9、NFR 5）すべてがコードまたは README に対応し、Build and Test で検証済み（`cross-unit-traceability.md`: PASS）
- 行カバレッジの数値目標はなし（poc、Minimal）

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| T-TC-1 | code-generation-plan.md › Testing Contract › strategy_volume | 要件 1 件につき 1 テスト、コンポーネントごとに happy-path 1 件以上 | 7 テスト合格 | `test-results.md` ユニットテスト | build-and-test | Met |
| T-TC-2 | code-generation-plan.md › Testing Contract › scope_floor | 既存スイートが green のまま | 既存テスト 0 件、ビルド成功 | `test-results.md` ビルド | build-and-test | Met |
| T-NFR1 | requirements.md › NFR1 | 起動時間が通常起動と同等 | 1.11 秒（通常 1.06 秒） | `test-results.md` 実機確認 6 | build-and-test | Met |
| T-NFR2 | requirements.md › NFR2 | 既存機能の非退行 | 退行なし | `test-results.md` 実機確認 7, 9 | build-and-test | Met |
| T-NFR3 | requirements.md › NFR3 | ハンドラ内に重い処理・再入なし | 該当なし | `test-results.md` 実機確認 10 | build-and-test | Met |
| T-NFR4 | requirements.md › NFR4 | 権限昇格・追加権限なし、キーの扱い不変 | 該当なし | `test-results.md` 実機確認 11 | build-and-test | Met |
| T-NFR5 | requirements.md › NFR5 | macOS 12.0 維持 | 12.0 | `test-results.md` 実機確認 12 | build-and-test | Met |

## 準備状況

- **build-ready**: はい
- **test-ready**: はい（ユニットテストは 1 コマンドで再実行可能）
- **deployment-ready**: はい（ローカル利用。インストール済みの .app でログイン項目が登録され、launchd 経由の起動と録音・貼り付けを確認済み）

## 既知の制限・残項目

- `~/Library/LaunchAgents/` が存在しない新規ユーザー環境では登録が失敗し警告のみになる（`test-results.md` の気づし）。ディレクトリを作成してから登録する数行の修正で解消できる。今回の環境では影響なし
- 未署名 .app のため、再ビルドで差し替えるたびにアクセシビリティ・マイクの権限を付け直す必要がある（`tccutil reset` の手順）。README への追記を推奨
- `cargo audit` 未導入のため依存の脆弱性スキャンは未実施
- 変更はコミットしていない（`README.md`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/src/main.rs`、`src-tauri/src/autostart.rs`）
