# Code Quality Assessment — any_transcribe

## Test Coverage

- **テストディレクトリ**: なし(`src-tauri/tests/` 不在、`#[cfg(test)]` / `#[test]` は 0 件、`ui/` にテストなし)。
- **テストフレームワーク**: なし(Cargo 標準テストハーネスも未使用)。
- **カバレッジ設定**: absent。
- **代替の動作確認手段**: `--transcribe-file <wav>` の CLI セルフテスト(`src-tauri/src/main.rs:118-144`、`README.md:65-69`)のみ。実 API キーとネットワークが必要で自動化されていない。
- **含意**: 自動起動の変更に対する回帰保護は手動確認(CLI と実機起動)のみ。scope `poc` では既存スイートの維持(現状 0 件)以外の新規テスト床はない。

## Linting, Formatting, and CI

- **Lint / フォーマッタ**: 設定ファイルなし(`rustfmt.toml`, `clippy.toml`, `.cargo/config.toml`, ESLint / Prettier いずれも不在)。rustfmt / clippy はデフォルト設定で実行可能だが、実行を強制する仕組みはない。`#[allow(...)]` による警告抑制は 0 件。
- **CI/CD**: なし(`.github/` 不在、Makefile なし)。ビルドは手元の `npm run build` のみ(`README.md:38-42`)。
- **署名・公証**: `tauri.conf.json` の `bundle.macOS` に `signingIdentity` 等がない。

## Documentation Quality

- `README.md`(日本語、69 行)が使い方・セットアップ・`.env` 変数表・仕組み・CLI を網羅。インストール版向けに `~/.config/anytranscribe/.env` へのコピーを案内済み(`README.md:24-28`)。
- Rust 側は関数単位の日本語 doc コメントが要所に付き、特に並行性の制約(`main.rs:146-149`, `main.rs:284-286`, `audio.rs:20-21`)と仕様判断(`inject.rs:5-10`)の「なぜ」が記録されている。評価: good。
- TODO / FIXME / HACK コメント: 0 件。

## Code Health Indicators

| 観点 | 評価 | 根拠 |
|---|---|---|
| 命名 | good | 関数名・状態名が明快 |
| 関数サイズ | fair | `finish_and_paste`(`main.rs:214-251`)はネストした `match` が 4 段。他は 30 行前後 |
| エラー処理方針 | good | I/O・API・録音の境界で `Result<_, String>` の日本語メッセージを返し、オーバーレイ表示で一貫 |
| エラー握りつぶし | fair | `let _ =` が `main.rs` 9 箇所(`Escape` 登録/解除 `:288` / `:296`、ウィンドウ show/hide/set_position、emit)、`audio.rs` 5 箇所、`config.rs` 2 箇所(`:16`, `:31`) |
| ロック扱い | fair | `Mutex::lock().unwrap()` が `main.rs` 13 箇所、`audio.rs` 2 箇所。毒化時に連鎖パニック。`expect` は `main.rs:115`, `:136` |
| 秘密情報 | good | API キーは環境変数 / `.env` 経由でハードコードなし。`.env` は `.gitignore:1` で除外 |
| セキュリティ設定 | fair | `csp: null`(`tauri.conf.json:35`)、`macOSPrivateApi: true`(`:10`)。ローカル静的 HTML のみのため実害は限定的 |

## Technical Debt

意図「ログイン時自動起動」に直接影響する順に列挙する。

1. **自動起動機構が存在しない**: プラグイン・plist・設定項目のいずれも無く、README にも記載なし。差し込み点は `architecture.md` の「Intent-Relevant Insertion Points」。
2. **設定探索が作業ディレクトリ依存**: `config.rs:15-34`。ログイン時起動では `~/.config/anytranscribe/.env` または `~/.anytranscribe.env` のみ有効(表は `dependencies.md`)。`$HOME` 未設定なら両方スキップ。
3. **設定は起動時一度きりの評価**(`main.rs:47-48`): 自動起動後に `.env` を置いても再起動まで反映されない。エラー時も常駐は継続しホットキー押下ごとにエラー表示(`main.rs:155-160`)。
4. **`.env` 読み込み失敗の黙殺**(`config.rs:16`, `:31`): 「キーが見つからない」以外の原因が表面化しない。探索経路の記録が望ましい。
5. **グローバルショートカットプラグインのデッドロック制約**(既知・明文化済み、`main.rs:146-149`, `:284-286`): ハンドラ内で `register` / `unregister` / `on_shortcut` を同期で呼ぶと再ロックでデッドロック。トレイの `on_menu_event`(`main.rs:401`)も `on_hotkey` を共有しているため、自動起動トグルを追加する場合も重い同期処理・プラグイン再入をハンドラ内で行わないこと。
6. **開発ビルドとインストール版のパス差**: `npm run dev` は `src-tauri/target/debug/any-transcribe` を実行する。`current_exe()` 基準の登録方式だと debug バイナリを指す経路が残るリスク。
7. **署名・公証設定なし**(`tauri.conf.json:38-46`): ログイン項目の表示名や許可ダイアログの挙動に影響しうる。
8. **ルート `.env` の非標準キー名** `OPEN_AI_API_KEY`(`config.rs:46-47` が両名対応): HOME 配下へコピーしても同名で運用される点は要認識。
9. **`main.rs` の単一ファイル複数責務**(437 行): 状態機械・オーバーレイ配置・トレイ・CLI が同居。自動起動トグルを足すとさらに肥大。
10. **テスト・lint・CI の不在**: 上記「Test Coverage」「Linting, Formatting, and CI」。

## Risk Summary for the Active Intent

| リスク | 深刻度 | 緩和の方向 |
|---|---|---|
| 自動起動しても設定が読めず `error` を表示し続ける | 高 | HOME 配下の経路を前提に案内し、探索結果を記録する |
| 開発時登録が debug バイナリを指す | 中 | `.app` 前提の登録方式を選ぶ、または登録経路を検証する |
| ハンドラ内のプラグイン再入でデッドロック | 中 | 既存規約(遷移のみ・非同期化)を踏襲 |
| 未署名アプリのログイン項目挙動 | 低〜中 | 採用 API と macOS 版下限を設計時に確認 |
| 回帰検出手段がない | 中 | 手動確認手順を明文化。poc では新規テスト床なし |
