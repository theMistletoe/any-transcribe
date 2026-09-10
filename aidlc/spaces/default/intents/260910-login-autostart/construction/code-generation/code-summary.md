# Code Summary — ログイン時の自動起動

## 変更・追加したファイル

| ファイル | 種別 | 内容 |
|---|---|---|
| `src-tauri/src/autostart.rs` | 新規 | `CliAction` 列挙と `parse_cli`、`.app` 内実行かの判定 `is_bundled_app` / `should_register`、`auto-launch`（LaunchAgent 方式）を包む `enable_if_bundled` / `disable`、末尾に 7 件のユニットテスト |
| `src-tauri/src/main.rs` | 変更 | `mod autostart;` 追加。`main()` の引数処理を `parse_cli` 経由に変更（`--transcribe-file` の判定条件は従来と同一）。`--disable-autostart` 分岐を追加（成功で「自動起動を解除しました」と終了コード 0、失敗で標準エラーに理由と終了コード 1）。`setup` 内の `app.manage(...)` 直後に `enable_if_bundled()` を呼び、`Err` は `eprintln!` して起動を続行 |
| `src-tauri/Cargo.toml` | 変更 | `auto-launch = "0.5"` を追加 |
| `src-tauri/Cargo.lock` | 変更 | `auto-launch 0.5.0` と推移依存（`dirs 4.0.0`、`dirs-sys 0.3.7`、`redox_users 0.4.6`、`winreg 0.10.1`）を追加。既存エントリの削除・バージョン変更なし |
| `README.md` | 変更 | 「自動起動」節を追加（登録タイミング、開発ビルド除外、冪等性、解除方法 2 通り、再登録の注意） |

`ui/`、`src-tauri/capabilities/`、`tauri.conf.json` は変更なし。

## 主な実装判断

- **`auto-launch` は 0.5.0 に固定。** crates.io の最新は 0.6.0 だが、0.6.0 は `SMAppService` 対応のため macOS 13 向けの依存（`smappservice-rs` / `objc2-service-management`）を常に引き込む。計画（ADR-1）と NFR5（macOS 12.0 維持）に沿って 0.5 系を採用した。将来 0.6 に上げる場合は `set_use_launch_agent(true)` を `set_macos_launch_mode(MacOSLaunchMode::LaunchAgent)` に変える 1 行で済む。
- **`.app` 内かの判定はパス構成要素で行う**（`<名前>.app` / `Contents` / `MacOS` / `<バイナリ>` の並び）。文字列の部分一致ではないため、非 UTF-8 のパスでも落ちない。
- **登録は `setup` 内で 1 回だけ同期に呼ぶ**（小さな plist の書き込みのみ）。ホットキー・トレイのハンドラには入れていない（NFR3）。
- **`disable()` は未登録でも成功扱い**（`auto-launch` 0.5.0 の LaunchAgent モードは plist 不在時に `Ok` を返す）。FR3.2 の「終了コード 0」を満たす。
- **`enable_if_bundled` は登録後に `is_enabled()` で plist の存在を確認**して `Ok(Some(有効か))` を返す。計画の `Some(true)` より情報量を増やしただけで契約は同じ。

## テスト結果

- 実行コマンド: `cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::`
- 結果: 7 passed / 0 failed / 0 ignored
  - FR1.3: `bundled_app_path_is_detected`、`debug_binary_path_is_not_bundled`、`release_binary_outside_bundle_is_not_bundled`、`debug_build_never_registers`
  - FR3.2: `disable_flag_is_parsed`
  - NFR2: `existing_selftest_flag_still_parsed`、`no_args_runs_app`
- テストは `~/Library/LaunchAgents/` に触れない
- `cargo build --manifest-path src-tauri/Cargo.toml`: 成功、警告 0 件
- 追加の動作確認: plist が存在しない状態で debug バイナリに `--disable-autostart` を付けて実行 → 「自動起動を解除しました」と表示され終了コード 0。plist は作成も削除もされていない
- 既存テストスイートは 0 件のため退行対象なし

## 計画からの逸脱

- なし。計画の Step 1〜9 をすべて完了した。`enable_if_bundled` の戻り値を `Some(true)` 固定から `Some(is_enabled())` に変えた点のみ計画より詳細になっている。

## 次工程（Build and Test）で手動確認が必要な項目

- FR1.1 / FR1.4: `npm run build` で生成した .app を起動し、`~/Library/LaunchAgents/AnyTranscribe.plist` が作られること、3 回起動しても 1 件のままであること
- FR1.2 / FR2.1 / FR2.2: 再起動 1 回でログイン後に常駐し、⇧⌘Space で録音できること。ログイン後の見え方が通常起動と同じであること
- FR3.1 / FR3.2: システム設定からの解除と `--disable-autostart` での解除
- 留意点: LaunchAgent は .app ではなくバイナリ `AnyTranscribe.app/Contents/MacOS/any-transcribe` を直接起動するため、初回はログイン後にトレイアイコンとマイク権限が通常起動と同じに動くことを確認する。未署名 .app ではシステム設定上の表示名が期待どおりでない可能性がある
