## Developer Code Scan Results

対象リポジトリ: `/Users/motoakitanaka/Desktop/any_transcribe`(単一リポジトリ、ワークスペース直下)。
スキャン種別: 初回フルスキャン(既存 CodeKB なし)。スキャン時点の HEAD は `0ff068d2c0da9817f77db11ceb863188b1c9d717`(2026-09-10 09:29 +0900, "init aidlc")。
アクティブな意図: 「ログイン時に自動起動したい」(`260910-login-autostart`)。深さ Minimal のため、自動起動に関わる箇所を優先して file:line 付きで記録する。

### Scan Coverage
- **Analyzed deeply**:
  - `./`(ルート直下の `package.json`, `README.md`, `.gitignore`, `.env` はキー名のみ確認・値は未読)
  - `src-tauri/src/`(`main.rs`, `config.rs`, `audio.rs`, `inject.rs`, `transcribe.rs` の全行)
  - `src-tauri/capabilities/`(`default.json`)
  - `src-tauri/tauri.conf.json`
  - `src-tauri/Cargo.toml`
  - `src-tauri/Info.plist`
  - `src-tauri/build.rs`
  - `ui/`(`index.html` 全行)
- **Skimmed only**:
  - `src-tauri/Cargo.lock/`(主要クレートの解決済みバージョンのみ grep 抽出)
  - `src-tauri/gen/schemas/`(生成物。`acl-manifests.json` のトップレベルキーと `capabilities.json` のみ確認。`.gitignore` 対象)
  - `src-tauri/icons/`(ファイル名のみ列挙)
  - `package-lock.json`, `.mcp.json`(アプリ本体に無関係のため未読/冒頭のみ)
  - 除外: `aidlc/`, `.claude/`, `.git/`, `node_modules/`, `src-tauri/target/`(debug/release のビルド成果物が存在するが未読)

### Packages Found
- `any-transcribe`(`src-tauri/Cargo.toml:2`)— Tauri v2 デスクトップアプリ(バイナリクレート)— Rust 2021 — グローバルホットキーで録音し OpenAI で書き起こしてアクティブアプリへ貼り付ける macOS 常駐ツール
- `any-transcribe`(`package.json:2`)— npm ラッパー(private)— JavaScript(依存は `@tauri-apps/cli` のみ)— `tauri dev` / `tauri build` を起動するだけの薄い層。フロントエンドのバンドラは無く、`ui/` を静的配信(`tauri.conf.json:7` の `frontendDist: "../ui"`)
- ソースファイル分類:
  - `src-tauri/src/main.rs`(437行)— Configuration + Controller/Handler + Service: プラグイン登録・`setup`・トレイ・状態機械(`Idle/Recording/Busy`)・オーバーレイ表示・CLI セルフテスト
  - `src-tauri/src/config.rs`(63行)— Configuration: `.env` 探索と `Config` 構築
  - `src-tauri/src/audio.rs`(253行)— Service: cpal による録音専用スレッド、ダウンミックス・リサンプル・WAV 化
  - `src-tauri/src/inject.rs`(43行)— Service: クリップボード書き込みと ⌘V 合成送出(enigo)
  - `src-tauri/src/transcribe.rs`(55行)— Service/外部連携: OpenAI `/audio/transcriptions` への multipart POST
  - `ui/index.html`(160行)— Static/UI: オーバーレイ表示。`window.__TAURI__.event.listen` で `status` / `level` イベントを受けるのみ(`ui/index.html:156-157`)

### Build System
- **Type**: npm(`package.json`)→ `@tauri-apps/cli` → Cargo(`src-tauri/Cargo.toml`)。`build.rs` は `tauri_build::build()` のみ(`src-tauri/build.rs:1-3`)
- **Config Files**: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/Info.plist`, `src-tauri/build.rs`
- **Build Dependencies**: `package.json`(scripts `dev`=`tauri dev`, `build`=`tauri build`)→ `src-tauri/`(Cargo)→ `ui/`(静的 HTML、ビルド工程なし)。リリースプロファイルは `strip`/`lto`/`codegen-units=1`(`src-tauri/Cargo.toml:23-26`)。バンドル対象は `app` と `dmg`、`minimumSystemVersion` は `12.0`(`src-tauri/tauri.conf.json:40-45`)。バンドル識別子は `com.motoaki.anytranscribe`(`src-tauri/tauri.conf.json:5`)
- 確認済みツールチェーン: cargo/rustc 1.97.1、node v22.18.0、npm 10.9.3。`node_modules/` と `src-tauri/target/{debug,release}` が存在(ビルド済み状態)
- 起動経路の要点(自動起動に直結):
  - `main.rs:41-45` — 引数 `--transcribe-file <wav>` があれば GUI なしのセルフテスト(`selftest`, `main.rs:118-144`)に分岐して終了
  - `main.rs:47-48` — `config::load()` と `config::shortcut_string()` を **起動時に一度だけ** 評価。`cfg` は `Result` のまま `AppState.cfg` に保持され(`main.rs:31`, `main.rs:80`)、失敗しても起動は継続する(エラーはページロード後 `main.rs:101-105` とホットキー時 `main.rs:155-160` にオーバーレイ表示)
  - `main.rs:60-71` — 登録プラグインは `tauri_plugin_global_shortcut` **のみ**。ハンドラは押下時に `AppState.main_shortcut` と一致すれば `on_hotkey` を呼ぶ
  - `main.rs:72-94` — `setup` クロージャ: macOS で `ActivationPolicy::Accessory`(Dock 非表示、`main.rs:73-74`)→ `app.manage(AppState{..})`(`main.rs:76-85`)→ `app.global_shortcut().register(main_shortcut)?`(`main.rs:87`)→ `setup_tray(app)?`(`main.rs:88`)→ メインウィンドウのカーソルイベント無視(`main.rs:90-92`)
  - `main.rs:95-113` — `on_page_load` 完了 250ms 後に、設定エラーなら `error`(8秒)、正常なら「<ショートカット> で音声入力」の `ready` 表示(2.6秒)をオーバーレイに出す。**ログイン時自動起動でもこの表示は必ず出る**
  - `main.rs:376-408` — `setup_tray`: `MenuItem` 2 つ(`"toggle"`=「録音の開始/停止(<表示>)」、`"quit"`=「終了」)をセパレータ区切りで `MenuBuilder` に積み、`TrayIconBuilder::with_id("tray")` にテンプレートアイコン(`include_bytes!("../icons/tray.png")`)と tooltip を付けて構築。`on_menu_event`(`main.rs:401-405`)は `event.id()` の文字列一致で `"toggle" => on_hotkey(app)`、`"quit" => app.exit(0)`。チェック付き項目(`CheckMenuItem`)は未使用
  - ウィンドウ定義は `tauri.conf.json:12-33` の `main` 1 枚(320x84、非表示起動 `visible: false`、`alwaysOnTop`、`transparent`、`skipTaskbar`、`visibleOnAllWorkspaces`)。`macOSPrivateApi: true`(`tauri.conf.json:10`)、`withGlobalTauri: true`(`tauri.conf.json:11`)、CSP は `null`(`tauri.conf.json:35`)
  - `src-tauri/Info.plist:5-8` — `NSMicrophoneUsageDescription` と `LSUIElement=true`(メニューバー常駐、Dock 非表示)

### APIs Discovered
- 外部 HTTP クライアント — `src-tauri/src/transcribe.rs:26-33` — 1 エンドポイント(`POST {OPENAI_BASE_URL}/audio/transcriptions`、Bearer 認証、multipart `model`/`file`/`language`/`prompt`、接続 20 秒・全体 300 秒タイムアウト)。応答は `text` フィールドのみ利用(`transcribe.rs:49-54`)
- Tauri イベント(Rust → WebView)— `main.rs:320`(`level` : `{level, elapsed}` を 120ms 周期)、`main.rs:338`(`status` : `{state, message}`)— 2 イベント。Tauri コマンド(`#[tauri::command]`)は **0 件**。WebView → Rust の呼び出しは存在しない
- グローバルショートカット — `main.rs:87`(メイン、既定 `Shift+Cmd+Space` / `config.rs:61-63`)、`main.rs:288`(録音中のみ `Escape` を `on_shortcut` で登録、`main.rs:296` で解除)— 2 種
- トレイメニュー — `main.rs:381-388` — 2 項目(`toggle`, `quit`)
- CLI — `main.rs:41-45` — `--transcribe-file <path>` 1 サブコマンド相当
- Capability / ACL — `src-tauri/capabilities/default.json:5-6` — ウィンドウ `main` に `core:default` のみ。`global-shortcut` の権限は宣言されていないが、プラグインは Rust 側からのみ使用しているため WebView 権限は不要(生成物 `src-tauri/gen/schemas/acl-manifests.json` には `global-shortcut` を含む 11 のマニフェストキーが存在)

### Frameworks & Libraries
解決済みバージョンは `src-tauri/Cargo.lock` から抽出(`Cargo.toml` の指定は括弧内)。
- tauri — 2.11.5(`"2"`, features `macos-private-api`, `tray-icon`, `image-png`)— アプリ基盤、トレイ、ウィンドウ、イベント
- tauri-plugin-global-shortcut — 2.3.2(`"2"`)— グローバルホットキー(内部で `global-hotkey` 0.8.0)
- tauri-runtime / tao / wry — 2.11.3 / 0.35.3 / 0.55.1 — ランタイム、ウィンドウ、WebView
- tray-icon / muda — 0.24.1 / 0.19.3 — トレイアイコンとメニュー(tauri 経由)
- tokio — 1.53.1(`"1"`, `time`, `macros`, `rt-multi-thread`)— 非同期タスクとスリープ
- reqwest — 0.13.4(`"0.13"`, `multipart`, `json`)— OpenAI API 呼び出し
- cpal — 0.18.1(`"0.18"`)— マイク録音
- hound — 3.5.1(`"3.5"`)— WAV エンコード
- arboard — 3.6.1(`"3"`)— クリップボード
- enigo — 0.6.1(`"0.6"`)— ⌘V キー合成
- dotenvy — 0.15.7(`"0.15"`)— `.env` 読み込み
- serde / serde_json — 1 / 1.0.151 — JSON ペイロード生成
- tauri-build — 2 — ビルドスクリプト
- @tauri-apps/cli — `^2`(devDependency)— `tauri dev` / `tauri build`
- **自動起動関連クレート(`tauri-plugin-autostart` 等)は Cargo.toml / Cargo.lock のいずれにも存在しない。** `LaunchAgent` / `SMAppService` / `LoginItem` などの参照もソース・設定・README のどこにもない(grep で 0 件)

### Test Coverage
- **Test Directories**: なし(`src-tauri/tests/` 不在、`#[cfg(test)]` / `#[test]` は 0 件、`ui/` にテストなし)
- **Test Frameworks**: なし(Cargo 標準テストハーネスも未使用)
- **Coverage Config**: absent
- 代替の動作確認手段: `--transcribe-file <wav>` の CLI セルフテスト(`main.rs:118-144`、`README.md:65-69`)のみ。実 API キーとネットワークが必要で自動化されていない

### Code Quality Indicators
- **Linting**: 設定ファイルなし(`rustfmt.toml`, `clippy.toml`, `.cargo/config.toml`, ESLint/Prettier いずれも不在)。rustfmt / clippy はデフォルト設定で実行可能だが、実行を強制する仕組みはない。`#[allow(...)]` による警告抑制は 0 件
- **CI/CD**: なし(`.github/` 不在、Makefile なし)。ビルドは手元の `npm run build` のみ(`README.md:38-42`)
- **Documentation**: `README.md`(日本語、69行)が使い方・セットアップ・`.env` 変数表・仕組み・CLI を網羅。Rust 側は関数単位の日本語 doc コメントが要所に付いており、特に並行性の制約(`main.rs:146-149`, `main.rs:284-286`, `audio.rs:20-21`)と仕様判断(`inject.rs:5-10`)の「なぜ」が記録されている。品質: good
- **命名 / 関数サイズ**: 命名は明快(good)。`finish_and_paste`(`main.rs:214-251`)はネストした `match` が 4 段(fair)。他は 30 行前後に収まる
- **エラー処理**: I/O・API・録音の境界では `Result<_, String>` で日本語メッセージを返し、ユーザーへオーバーレイ表示する方針で一貫(good)。ただし後述の `let _ =` による握りつぶしが一部にある

### Technical Debt Signals
- **自動起動機構が存在しない**: プラグイン・plist・設定項目のいずれも無く、`README.md` にも記載なし。意図の実現には新規追加が必要(前節参照)
- **設定ファイル探索が作業ディレクトリ依存**: `config.rs:15-34` の探索順は (1) `dotenvy::dotenv()`(カレントディレクトリから親を遡って `.env` を探す)→ (2) 実行ファイル隣の `.env`(`current_exe().parent()`)→ (3) `$HOME/.config/anytranscribe/.env` → (4) `$HOME/.anytranscribe.env`。dotenvy は既に設定済みの変数を上書きしないため、実環境変数 > 先に読まれたファイルの優先順になる(`config.rs:12-14` のコメントどおり)。**ログイン時自動起動では作業ディレクトリが `/` 等になり (1) は当たらず、`.app` 内の `Contents/MacOS/` に `.env` は無いので (2) も当たらない。よって (3)(4) の HOME 配下だけが有効経路**。`README.md:24-28` はインストール版向けに (3) へのコピーを案内済み。なお `$HOME` が未設定なら (3)(4) もスキップされる(`config.rs:24`)
- **ルート `.env` は非標準キー名**: `.env` には `OPEN_AI_API_KEY`(標準の `OPENAI_API_KEY` ではない)、`OPENAI_TRANSCRIBE_LANGUAGE`、`ANY_TRANSCRIBE_SHORTCUT` が定義されている(値は未読)。`config.rs:46-47` が両名に対応しているため動作するが、`~/.config/anytranscribe/.env` へコピーする際に同じ非標準名のまま運用される点は要認識
- **設定は起動時一度きりの評価**: `main.rs:47-48`。自動起動後に `.env` を置いても再起動するまで反映されない。エラー時も常駐は継続し、ホットキー押下ごとにエラーを表示(`main.rs:155-160`)
- **グローバルショートカットプラグインのデッドロック制約**(既知・コメントで明文化): ショートカットハンドラ(`main.rs:63-69`)はプラグイン内部ロックを保持したまま呼ばれるため、その中から `register` / `unregister` / `on_shortcut` を同期で呼ぶと再ロックでデッドロックする。対策として `on_hotkey`(`main.rs:150-172`)は状態遷移のみ行い、実処理は `tauri::async_runtime::spawn` に逃がす(`main.rs:146-149`)。`register_escape` / `unregister_escape`(`main.rs:287-297`)も必ず非同期タスク上から呼ぶ規約(`main.rs:284-286`)。トレイの `on_menu_event`(`main.rs:401`)はショートカットハンドラではないが同じ `on_hotkey` を共有しており、**新しいトレイ項目を追加する場合も重い同期処理をハンドラ内で行わない設計を踏襲する必要がある**
- **`Mutex::lock().unwrap()` の多用**: `main.rs` に 13 箇所、`audio.rs` に 2 箇所。ロック毒化(パニック伝播)時に連鎖パニックする。`expect` は `main.rs:115`(`run`)と `main.rs:136`(tokio ランタイム)の 2 箇所
- **`let _ =` によるエラー握りつぶし**: `main.rs` 9 箇所(`Escape` 登録/解除 `main.rs:288`/`296`、ウィンドウ show/hide/set_position、emit)、`audio.rs` 5 箇所、`config.rs` 2 箇所(`dotenvy` 読み込み失敗を無視、`config.rs:16`/`31`)。特に `.env` の読み込み失敗が黙殺されるため、自動起動時に「キーが見つからない」以外の原因(パースエラー等)は表面化しない
- **`main.rs` が単一ファイルで複数責務**(437行): 状態機械・オーバーレイ配置・トレイ・CLI セルフテストが同居。自動起動のトグルをトレイに足すとさらに肥大する
- **セキュリティ設定の緩さ**: `csp: null`(`tauri.conf.json:35`)、`macOSPrivateApi: true`(`tauri.conf.json:10`)。ローカル静的 HTML のみのため実害は限定的だが記録しておく。API キーは環境変数/`.env` 経由でハードコードなし(good)。`.env` は `.gitignore:1` で除外済み
- **署名・公証設定なし**: `tauri.conf.json` の `bundle.macOS` に `signingIdentity` 等がない。ログイン項目として登録する方式によっては未署名アプリの扱いが影響する可能性がある(設計側で要確認)
- **開発ビルドとインストール版のパス差**: `npm run dev` は `src-tauri/target/debug/any-transcribe` を実行する。自動起動の登録が `current_exe()` を基準にする方式だと、開発中に登録した経路が debug バイナリを指してしまうリスクがある
- TODO / FIXME / HACK コメント: 0 件

## Handoff Summary
- **Intent-relevant finding**: 自動起動の仕組みは現状まったく存在せず(`tauri-plugin-autostart` 未導入、LaunchAgent / Login Item への参照なし)、追加の差し込み点は `main.rs:60-71` のプラグイン登録チェーン、`main.rs:72-94` の `setup`、`main.rs:376-408` の `setup_tray`(`on_menu_event` は `main.rs:401-405` で `id` 文字列一致)の 3 箇所に集約される。WebView からの呼び出しは一切ないため(`ui/index.html:156-157` はイベント受信のみ)、Rust 側だけで完結させれば `src-tauri/capabilities/default.json:6` の `core:default` を変更する必要はない。ログイン時起動で最も影響を受けるのは `config.rs:15-34` の `.env` 探索順で、作業ディレクトリ依存の (1) と実行ファイル隣の (2) は当たらず、`~/.config/anytranscribe/.env` または `~/.anytranscribe.env` のみが有効経路になる(`README.md:24-28` が前者を案内済み)。設定失敗でも常駐は継続し、`main.rs:95-113` により起動 250ms 後にオーバーレイでエラー(8 秒)または ready(2.6 秒)が表示される。
- **Risks / follow-up**:
  - グローバルショートカットプラグインのデッドロック制約(`main.rs:146-149`, `main.rs:284-286`)を、自動起動トグルをトレイに追加する際にも踏襲すること(ハンドラ内で重い同期処理・プラグインの再入をしない)。
  - 自動起動登録が実行ファイルパスに基づく方式の場合、`npm run dev`(debug バイナリ)で登録すると誤った経路が残る。インストール済み `.app`(識別子 `com.motoaki.anytranscribe`, `tauri.conf.json:5`)を前提に設計すること。
  - `minimumSystemVersion` は `12.0`(`tauri.conf.json:44`)。採用する macOS のログイン項目 API によっては対応バージョンの下限が変わりうるので、設計時に確認が必要。
  - 署名・公証設定がない(`tauri.conf.json:38-46`)。ログイン項目の表示名や許可ダイアログの挙動に影響しうる。
  - テスト・lint・CI がいずれも存在しないため、自動起動の変更に対する回帰保護は手動確認(`--transcribe-file` CLI と実機起動)のみ。scope `poc` では既存スイートの維持(現状 0 件)以外の新規テスト床はない。
  - `.env` の読み込み失敗は `config.rs:16`/`31` で黙殺される。自動起動時の設定トラブルを切り分けるには、少なくとも探索した経路の記録が望ましい。
