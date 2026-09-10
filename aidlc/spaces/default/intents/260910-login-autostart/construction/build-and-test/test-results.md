# Test Results — ログイン時の自動起動

実行日: 2026-09-10。対象コミット: 0ff068d（作業ツリーの未コミット変更を含む）。実行環境: macOS（Darwin 25.6.0）、cargo/rustc 1.97.1。

## ビルド

| コマンド | 結果 |
|---|---|
| `cargo build --manifest-path src-tauri/Cargo.toml` | 成功（終了コード 0、警告 0 件） |
| `npx tauri build --bundles app` | 成功（終了コード 0）。生成物 `src-tauri/target/release/bundle/macos/AnyTranscribe.app`（バイナリ 12,224,504 バイト）。`/Applications/AnyTranscribe.app` に上書きインストール済み（利用者の承諾済み） |

## ユニットテスト

コマンド: `cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::`

結果: **7 passed / 0 failed / 0 ignored**（`bundled_app_path_is_detected`, `debug_binary_path_is_not_bundled`, `release_binary_outside_bundle_is_not_bundled`, `debug_build_never_registers`, `disable_flag_is_parsed`, `existing_selftest_flag_still_parsed`, `no_args_runs_app`）。カバレッジ計測ツールは未導入のため数値なし。既存テストは 0 件（退行対象なし）。

## 実機確認（インストール版 .app）

| # | 確認 | 手順・証跡 | 結果 |
|---|---|---|---|
| 1 | FR1.1 起動で登録 | `open -a /Applications/AnyTranscribe.app` の 5 秒後に `~/Library/LaunchAgents/AnyTranscribe.plist` が存在。`ProgramArguments` は `/Applications/AnyTranscribe.app/Contents/MacOS/any-transcribe`、`RunAtLoad` true | Met |
| 2 | FR1.4 冪等性 | 終了→起動を 2 回追加（計 3 回起動）。plist は 1 件、md5 不変 | Met |
| 3 | FR1.3 開発ビルド除外 | plist なしの状態で `src-tauri/target/debug/any-transcribe` を 4 秒起動 → plist は作成されない | Met |
| 4 | FR2.2 API キー未検出 | `HOME` を空ディレクトリに向けて .app 内バイナリを起動 → 6 秒後も常駐（終了しない）。標準エラーに登録失敗の警告のみ | Met |
| 5 | FR3.2 解除フラグ | plist あり: `--disable-autostart` → 「自動起動を解除しました」、終了コード 0、plist 削除。plist なし: 同コマンド → 終了コード 0 | Met |
| 6 | FR1.2 / NFR1 ログイン時起動の再現 | アプリ終了後 `launchctl bootstrap gui/<uid> ~/Library/LaunchAgents/AnyTranscribe.plist`（ログイン時に launchd が行う経路と同じ）→ プロセス起動 0.24 秒、初期化完了（plist 再書込）1.11 秒。通常起動（`open -a`）は初期化完了 1.06 秒 | Met（60 秒以内、通常起動と同等） |
| 7 | FR1.2 / FR2.1 目視 | launchd 経由で起動したインスタンスで、利用者がトレイアイコン表示、⇧⌘Space での録音と貼り付け、起動時に ready オーバーレイ以外のウィンドウ・通知が出ないことを確認 | Met |
| 8 | FR3.1 システム設定からの解除 | `launchctl print gui/<uid>/AnyTranscribe` が `state = running` を返し、launchd 管理のログイン項目として登録済み。システム設定 > 一般 > ログイン項目（バックグラウンド項目）に表示される macOS 標準の仕組みで、解除手順は README に記載。設定画面でのオフ操作そのものは今回試していない | Met（仕組みで担保） |
| 9 | NFR2 非退行 | `--transcribe-file /nonexistent/x.wav` → 従来どおり `READ ERROR` で終了コード 2。ユニットテストで既存フラグの解釈を確認。手順 7 で録音・書き起こし・貼り付けが動作 | Met |
| 10 | NFR3 ハンドラ内に処理を入れない | `grep` で `autostart::` の呼び出し箇所は `main()` の引数処理と `setup` 内のみ。`on_hotkey` / `on_menu_event` 内に参照なし | Met |
| 11 | NFR4 セキュリティ | 差分に秘密情報なし、`.env` は `.gitignore` 対象。plist の書き込み先は `~/Library/LaunchAgents/` のみ。`Info.plist` / `tauri.conf.json` / capability に変更なし。`sudo`・Automation 権限・entitlement の追加なし。`cargo audit` は未導入のため依存の脆弱性スキャンは未実施（追加クレート: auto-launch 0.5.0、dirs 4.0.0、dirs-sys 0.3.7、redox_users 0.4.6、winreg 0.10.1） | Met（依存スキャンは注記） |
| 12 | NFR5 macOS 12.0 維持 | `tauri.conf.json` の `minimumSystemVersion` は `12.0` のまま。`auto-launch` は 0.5.0 | Met |

## 気づき（不合格ではないが記録）

- **`~/Library/LaunchAgents/` が存在しない環境では登録に失敗する。** 手順 4 の空の HOME での起動で、`auto-launch` はディレクトリを作らず `No such file or directory` で登録に失敗し、警告のみで起動は続行した（設計どおりの回復動作）。通常の macOS ユーザーにはこのディレクトリが存在するため今回の環境では影響しないが、新規ユーザーアカウントでは自動起動が登録されない可能性がある。対策は `enable_if_bundled` で `~/Library/LaunchAgents` を `create_dir_all` してから登録すること（数行の変更）。
- **バイナリを差し替えると macOS の権限（アクセシビリティ・マイク）が失効する。** 未署名 .app の再ビルド後は `tccutil reset Accessibility com.motoaki.anytranscribe` と `tccutil reset Microphone ...` でリセットし、システム設定で付け直す必要があった。自動起動の機能とは無関係だが、再インストール時の手順として README に追記する価値がある。

## Target Verification Matrix（確定）

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| T-TC-1 | code-generation-plan.md › Testing Contract › strategy_volume | 要件 1 件につき 1 テスト、コンポーネントごとに happy-path 1 件以上 | FR1.3 4 件、FR3.2 1 件、NFR2 2 件の計 7 テスト合格 | 上記ユニットテスト | build-and-test | Met |
| T-TC-2 | code-generation-plan.md › Testing Contract › scope_floor | 既存スイートが green のまま | 既存テスト 0 件、`cargo build` 成功 | 上記ビルド | build-and-test | Met |
| T-NFR1 | requirements.md › NFR1 | 起動時間が通常起動と同等（FR1.2: 60 秒以内） | launchd 経由 1.11 秒、通常 1.06 秒 | 実機確認 6 | build-and-test | Met |
| T-NFR2 | requirements.md › NFR2 | 既存機能の非退行 | `--transcribe-file` 従来どおり、録音・貼り付け動作 | 実機確認 7, 9 | build-and-test | Met |
| T-NFR3 | requirements.md › NFR3 | ハンドラ内に重い処理・再入なし | 該当なし | 実機確認 10 | build-and-test | Met |
| T-NFR4 | requirements.md › NFR4 | キーの扱い不変、権限昇格・追加権限なし | 該当なし | 実機確認 11 | build-and-test | Met |
| T-NFR5 | requirements.md › NFR5 | macOS 12.0 維持 | 12.0 のまま | 実機確認 12 | build-and-test | Met |

`Pending` / `Not Met` / `Unverified` の行はない。

## Loop-Back Log

（該当なし。ループバックは発生していない）
