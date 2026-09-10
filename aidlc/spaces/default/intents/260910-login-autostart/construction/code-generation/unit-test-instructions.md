# Unit Test Instructions — ログイン時の自動起動

## テストの枠組み

- Rust 標準のテスト（`#[cfg(test)] mod tests` + `#[test]`）を使う。追加のテストフレームワークや設定ファイルは不要
- テストは `src-tauri/src/autostart.rs` の末尾に置く。CLI 引数の振り分け関数（`parse_cli`）を `main.rs` に置く場合はそのテストも `autostart.rs` 側からは呼べないので、`parse_cli` は `autostart.rs` に置いてまとめてテストする
- テスト対象はすべて引数から結果を返す純粋関数にする（`Path` や `&[String]` を受け取る）。実際のログイン項目の登録・解除（ファイル書き込み）はテストしない。実挙動は Build and Test の手動確認で担保する

## 実行コマンド（この作業単位に限定）

```bash
cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::
```

- `autostart::` のフィルタで、このモジュールのテストだけを実行する
- 初回はプロジェクト全体のコンパイルが走るため数分かかる。2 回目以降は差分ビルド
- テストを書く前に、このコマンドが「0 tests」で正常終了することを確認する（Step 5）

## 期待するテスト（要件駆動、Minimal 戦略: 要件 1 件につき 1 テスト＋幸せな経路）

| # | テスト名（案） | 検証内容 | 対応要件 |
|---|---|---|---|
| 1 | `bundled_app_path_is_detected` | `/Applications/AnyTranscribe.app/Contents/MacOS/any-transcribe` → `is_bundled_app` が true | FR1.3 |
| 2 | `debug_binary_path_is_not_bundled` | `.../src-tauri/target/debug/any-transcribe` → false | FR1.3 |
| 3 | `release_binary_outside_bundle_is_not_bundled` | `.../src-tauri/target/release/any-transcribe` → false | FR1.3 |
| 4 | `debug_build_never_registers` | .app 内パスでも `should_register(path, true)` が false、`should_register(path, false)` が true | FR1.3 |
| 5 | `disable_flag_is_parsed` | `["any-transcribe", "--disable-autostart"]` → 解除アクション | FR3.2 |
| 6 | `existing_selftest_flag_still_parsed` | `["any-transcribe", "--transcribe-file", "x.wav"]` → 既存のセルフテストアクション（パス付き） | NFR2 |
| 7 | `no_args_runs_app` | `["any-transcribe"]` → 通常起動アクション | NFR2 |

合計 7 テスト。カバレッジ目標は設けない（poc、既存テスト 0 件）。判定関数と引数解釈の分岐がすべて 1 度は通ることを目標とする。

## モック・スタブ

- 不要。`current_exe()` や `auto-launch` の呼び出しはテスト対象の純粋関数の外側（`enable_if_bundled` / `disable`）に閉じ込め、テストではパスと引数を直接渡す

## テストデータ

- 固定のパス文字列と引数配列のみ。ファイルや環境変数は使わない
- テストは実行環境の `~/Library/LaunchAgents/` に一切触れないこと
