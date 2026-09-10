# Build Instructions — ログイン時の自動起動

対象: `code-generation/code-summary.md` に記載の変更（`src-tauri/src/autostart.rs` 新規、`main.rs`、`Cargo.toml`、README）。計画は `code-generation/code-generation-plan.md`、ユニットテストの手順は `code-generation/unit-test-instructions.md` を参照。

## 依存関係のインストール

- Rust ツールチェーン（rustup 経由、確認済み: cargo / rustc 1.97.1）
- Node.js と npm（`@tauri-apps/cli` v2 を `package.json` の devDependencies で使用）
- 初回のみ:

```bash
npm install
```

- Rust の依存は `cargo build` が自動取得する。今回追加された `auto-launch 0.5.0` も同様

## 環境設定

- API キー: リポジトリ直下の `.env`（開発時）または `~/.config/anytranscribe/.env`（インストール版・ログイン時起動）。ビルド自体には不要
- 追加の環境変数、設定ファイル、ローカルサービスは不要
- ログイン項目の登録先は `~/Library/LaunchAgents/AnyTranscribe.plist`。ビルドでは触らない

## ビルドコマンド

```bash
# バックエンドのみ（開発ビルド、テストもこのプロファイル）
cargo build --manifest-path src-tauri/Cargo.toml

# インストール版 .app の生成（release、.dmg は省略）
npx tauri build --bundles app
# 生成物: src-tauri/target/release/bundle/macos/AnyTranscribe.app

# .app と .dmg の両方（README の手順）
npm run build
```

## ビルドの確認

- `cargo build` が終了コード 0、警告 0 件で終わること
- `src-tauri/target/release/bundle/macos/AnyTranscribe.app/Contents/MacOS/any-transcribe` が生成されること
- ユニットテスト（この作業単位に限定）:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::
```

期待: 7 passed / 0 failed

## よくある問題

- `npx tauri build` が `frontendDist` を見つけられない: `ui/index.html` があるリポジトリ直下で実行する
- release ビルドは `lto = true` / `codegen-units = 1` のため数分かかる（初回は依存のコンパイルも含めてさらに長い）
- `auto-launch` を 0.6 系に上げると macOS 13 前提の依存が入り `set_use_launch_agent` が非推奨になる。0.5 系に固定してある（`code-summary.md` の判断を参照）
- 署名・公証は設定していない。生成した .app は未署名のまま動作する前提（ローカル利用）
