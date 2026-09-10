# Integration Test Instructions — ログイン時の自動起動

## 方針

テスト戦略は Minimal のため、統合テストのコードは生成しない（`code-generation/unit-test-instructions.md` のユニットテスト 7 件がコード上の検証のすべて）。ログイン項目の実挙動は OS との統合そのものなので、以下の手動・半自動の確認で代替する。結果は `test-results.md` の Target Verification Matrix に記録する。

## 実機確認の手順（インストール版 .app に対して）

前提: `npx tauri build --bundles app` で生成した .app を `/Applications/AnyTranscribe.app` に配置してあること。`~/.config/anytranscribe/.env` に API キーがあること。

1. **登録（FR1.1）**: `/Applications/AnyTranscribe.app` を起動し、数秒後に `~/Library/LaunchAgents/AnyTranscribe.plist` が存在することを確認する
2. **冪等性（FR1.4）**: アプリを終了して再起動する操作を 3 回繰り返し、plist が 1 件のままであること、内容（実行パス）が変わらないことを確認する
3. **開発ビルド除外（FR1.3）**: plist を退避した状態で `src-tauri/target/debug/any-transcribe` を起動し、plist が作られないことを確認する
4. **ログイン時起動の再現（FR1.2 / NFR1）**: アプリを終了してから `launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/AnyTranscribe.plist` を実行し、プロセスが起動するまでの時間を計る。ログイン時に launchd が行う起動と同じ経路で起動する。メニューバーにアイコンが出て ⇧⌘Space で録音できることを目視で確認する
5. **見え方（FR2.1）**: 手順 4 の起動直後に、短い ready オーバーレイ以外のウィンドウや通知が出ないことを目視で確認する
6. **API キー未検出（FR2.2）**: `HOME` を空のディレクトリに向けて .app 内のバイナリを起動し、プロセスが常駐し続けること（終了しないこと）を確認する。ホットキー押下時のエラー表示は目視
7. **解除（FR3.2）**: `.../AnyTranscribe.app/Contents/MacOS/any-transcribe --disable-autostart` を、plist がある状態とない状態の両方で実行し、いずれも終了コード 0 で plist が存在しない状態になることを確認する
8. **システム設定からの解除（FR3.1）**: システム設定 > 一般 > ログイン項目 で AnyTranscribe（またはバックグラウンド項目）をオフにできることを目視で確認する

## 記録

各手順の実測値と証跡（コマンド出力、目視結果）を `test-results.md` に残す。
