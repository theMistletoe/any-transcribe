# Code Generation Plan — ログイン時の自動起動

対象: 単一の作業単位（Unit 分割なし）。要件は `inception/requirements-analysis/requirements.md`（FR1〜FR3、NFR1〜NFR5）。既存コードの把握は `aidlc/spaces/default/codekb/any_transcribe/`（差し込み点は architecture.md の Intent-Relevant Insertion Points）。

## 実現方式の決定（ADR-1: ログイン項目の登録方式）

**Context**: macOS でアプリをログイン時に起動させる方法は複数あり、要件は「インストール版 .app の起動時に自動登録（FR1.1/FR1.3）」「権限昇格や追加のシステム権限を必要としない（NFR4）」「macOS 12.0 を維持（NFR5）」「コマンドラインからの解除（FR3.2）」を求めている。

**Decision**: Rust クレート `auto-launch` を直接使い、**LaunchAgent 方式**（`~/Library/LaunchAgents/` に plist を書く）で登録する。登録対象の実行ファイルは `std::env::current_exe()` で得たインストール版 .app 内のバイナリとする。

**Alternatives Rejected**:
- `tauri-plugin-autostart`（内部で同じ `auto-launch` を使う Tauri 公式プラグイン）: 有効化・無効化の API が Tauri の `AppHandle` を必要とするため、GUI を立ち上げずに解除する CLI フラグ（FR3.2）の実装が回りくどくなる。得られる機能は `auto-launch` 直接利用と同じなので、依存を 1 段減らして直接使う。
- AppleScript によるログイン項目登録（`auto-launch` の AppleScript モード）: 初回に「AnyTranscribe が System Events を制御しようとしています」という Automation 権限ダイアログが出る。NFR4（追加のシステム権限を必要としない）に反する。
- `SMAppService`（Apple の公式 API）: macOS 13 以上が必要で NFR5（12.0 維持）に反する。
- LaunchAgent plist の手書き: 動作は同じだが、パスのエスケープや既存 plist の扱いを自前で持つことになる。`auto-launch` が同じことを実績のあるコードで行うため採用しない。

**Consequences**: LaunchAgent 方式のログイン項目は「システム設定 > 一般 > ログイン項目」では「バックグラウンドでの実行を許可」側に表示される（macOS 13 以降）。ここで OFF にすれば解除できる（FR3.1）。plist は実行ファイルの絶対パスを指すため、.app を移動した場合は次回手動起動時に FR1.1 で再登録され自己修復する。セキュリティ・コンプライアンス上の影響: 書き込み先は利用者自身のホーム配下のみで、権限昇格はなく、API キーの扱いは変えない。

## 変更範囲（Blast Radius）

| ファイル | 変更 | 影響 |
|---|---|---|
| `src-tauri/Cargo.toml` / `Cargo.lock` | 依存 `auto-launch` を追加 | 低（ビルド依存のみ） |
| `src-tauri/src/autostart.rs` | 新規。判定関数と登録・解除のラッパー | 低（新規モジュール） |
| `src-tauri/src/main.rs` | CLI フラグ分岐の追加、`setup` 内で登録を呼ぶ | 低（既存の `--transcribe-file` 分岐の隣に追加、既存ロジックは不変） |
| `README.md` | 自動起動の説明と解除方法 | なし |

フロントエンド（`ui/`）、capability（`src-tauri/capabilities/default.json`）、`tauri.conf.json` は変更しない（Rust 側の直接呼び出しのみなので capability の追加は不要）。

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "org",
  "ordering": "implement each applicable testable layer, then write and run",
  "scope": "poc",
  "test_strategy": "minimal",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra`, `classic` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    }
  ],
  "obligations": {
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
    ],
    "scope_floor": [
      "Keep the existing test suite green.",
      "This scope adds no extra new-test floor beyond the selected test strategy."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "test-after",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Data model / database behavior - implement.",
      "Data model / database behavior - write and run its tests after implementation.",
      "Repository / data access - implement.",
      "Repository / data access - write and run its tests after implementation.",
      "Business logic - implement.",
      "Business logic - write and run its tests after implementation.",
      "API / endpoint - implement.",
      "API / endpoint - write and run its tests after implementation.",
      "Frontend behavior - implement.",
      "Frontend behavior - write and run its tests after implementation.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:ddd208517f68585f816e80821872bd21e26dc15e7bf545c6a78ec96b6afc20da",
  "contract_sha256": "sha256:66bcb80b129d095dbd1d20b61b8110e4b07f6ef48b0a08e0e2563def52537a40"
}
```

契約の `plan_profile.steps` のうち、この作業に該当する層は「Business logic」（判定関数と登録・解除ラッパー）と「API / endpoint」に相当する CLI 入口のみ。データモデル・リポジトリ・フロントエンドの層は該当しないため省く。方式は test-after のまま変えない。

## 実装ステップ（test-after: 各層を実装してからその層のテストを書く）

- [x] **Step 1. 依存の追加** — `src-tauri/Cargo.toml` に `auto-launch` を追加し、`cargo build --manifest-path src-tauri/Cargo.toml` で解決できることを確認する。バージョンは crates.io の最新 0.5 系を使い、`Cargo.lock` を更新する。（FR1.1）
- [x] **Step 2. `autostart.rs` の作成** — 新規モジュール `src-tauri/src/autostart.rs`:
  - `is_bundled_app(exe: &Path) -> bool`: パスに `.app/Contents/MacOS/` を含むかで .app 内実行かを判定（FR1.3）
  - `should_register(exe: &Path, debug_build: bool) -> bool`: `!debug_build && is_bundled_app(exe)`（FR1.3。呼び出し側は `cfg!(debug_assertions)` を渡す）
  - `launcher(exe: &Path) -> Result<AutoLaunch, String>`: `AutoLaunchBuilder` にアプリ名 `AnyTranscribe`、実行パス、LaunchAgent モードを設定して構築
  - `enable_if_bundled() -> Result<Option<bool>, String>`: `current_exe()` を取り、`should_register` が偽なら `Ok(None)`、真なら `enable()` を呼んで `Ok(Some(true))`。`auto-launch` の `enable` は既存 plist を上書きするため重複登録にならない（FR1.4）
  - `disable() -> Result<(), String>`: 現在の実行パスで `disable()` を呼ぶ。未登録でも成功扱い（FR3.2）
  - すべてのエラーは `String` で呼び出し側へ返し、黙殺しない
- [x] **Step 3. CLI フラグ `--disable-autostart` の追加** — `main.rs` の `main()` 冒頭、既存の `--transcribe-file` 分岐の隣に `--disable-autostart` 分岐を追加。`autostart::disable()` を呼び、成功なら「自動起動を解除しました」を標準出力して終了コード 0、失敗なら理由を標準エラーに出して終了コード 1。引数解釈は `parse_cli(&[String]) -> CliAction` として `autostart.rs` か `main.rs` の純粋関数に切り出し、テスト可能にする（FR3.2）
- [x] **Step 4. `setup` での自動登録** — `main.rs` の `setup` クロージャ内、`app.manage(...)` の直後に `autostart::enable_if_bundled()` を呼ぶ。結果は `Ok(Some(_))` → 何もしない、`Ok(None)` → 開発ビルドなので何もしない、`Err(e)` → `eprintln!` で警告して起動は続行（登録失敗は起動を止める理由にならない: 回復可能エラー）。ホットキー・トレイのハンドラ内には一切入れない（NFR3）。（FR1.1、FR2.1、FR2.2 は既存挙動を変えないことで満たす）
- [x] **Step 5. テストランナーの確認** — `cargo test --manifest-path src-tauri/Cargo.toml --bin any-transcribe autostart::` が（テスト 0 件でも）コンパイル・実行できることを確認する
- [x] **Step 6. ユニットテストの作成と実行** — `autostart.rs` の `#[cfg(test)] mod tests` に要件駆動のテストを書く（詳細は `unit-test-instructions.md`）。Step 5 のコマンドで全件 pass を確認する:
  - `is_bundled_app`: .app 内パスで true、`target/debug/any-transcribe` で false、`target/release/any-transcribe` で false（FR1.3）
  - `should_register`: .app 内でも `debug_build=true` なら false（FR1.3）
  - `parse_cli`: `--disable-autostart` を解除アクションに、`--transcribe-file x.wav` を既存アクションに、引数なしを通常起動に振り分ける（FR3.2、NFR2）
- [x] **Step 7. ビルド確認** — `cargo build --manifest-path src-tauri/Cargo.toml` が警告なしで通ること。既存の CLI セルフテスト分岐が変わっていないことをコード上で確認する（NFR2）
- [x] **Step 8. README の更新** — 「自動起動」節を追加: インストール版を一度起動すると登録されること、開発ビルドでは登録されないこと、解除方法（システム設定 > 一般 > ログイン項目、および `.../AnyTranscribe.app/Contents/MacOS/any-transcribe --disable-autostart`）、解除後に手動起動すると再登録されること（FR3.3）
- [x] **Step 9. 変更ファイル一覧の記録** — 変更・追加したアプリケーションソースのパスをすべて報告する（`source-manifest.json` の材料）

## 要件とステップの対応

| 要件 | ステップ | 検証 |
|---|---|---|
| FR1.1 | 2, 4 | 手動（Build and Test で .app を起動しログイン項目を確認） |
| FR1.2 | 4 | 手動（再起動 1 回） |
| FR1.3 | 2, 6 | ユニットテスト |
| FR1.4 | 2 | `auto-launch` の上書き動作（手動で 3 回起動して確認） |
| FR2.1 / FR2.2 | 4（既存挙動を変えない） | 手動 |
| FR3.1 | ADR-1 | 手動 |
| FR3.2 | 3, 6 | ユニットテスト＋手動 |
| FR3.3 | 8 | README 目視 |
| NFR1 | 4（登録処理は plist 書き込みのみ） | 手動 |
| NFR2 | 3, 6, 7 | ユニットテスト＋`cargo build` |
| NFR3 | 4 | コードレビュー |
| NFR4 | ADR-1 | コードレビュー |
| NFR5 | ADR-1 | `tauri.conf.json` の値が不変であること |

## 設定ファイル・ドキュメント・デプロイ成果物

- 設定ファイル: `Cargo.toml` の依存追加のみ。`tauri.conf.json`、capability は不変
- ドキュメント: README（Step 8）。コード内は各公開関数に 1 行のドキュメントコメント
- データベース・マイグレーション・API 層・IaC・Dockerfile: 該当なし（デスクトップアプリ内の変更）
- 統合テスト: 該当なし（Minimal 戦略、ログイン項目の実挙動は Build and Test の手動確認で担保）

## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-09-10T00:29:29Z
**Iteration:** 1

### Findings

| ID | Severity | Finding | Evidence | Suggested action |
|---|---|---|---|---|
| R-01 | Major | FR3.2 の受け入れ基準（未登録状態でも `--disable-autostart` が終了コード 0 で終わる）は、`auto-launch` 0.5.0 の LaunchAgent 方式 `disable()` が「plist が存在しない場合も `Ok` を返す」という前提のみに依存している。この挙動はユニットテストの対象外（`unit-test-instructions.md` が実ファイル操作をテストしないと明記）で、`code-summary.md` が報告する検証も debug バイナリで一度実行しただけの手動確認であり、実際の登録パス（インストール版 .app のパス）に対する `disable()` の挙動は未確認。`traceability.json` は FR3.2 を `OK` として `main.rs` を指しているが、この根幹の前提はサードパーティクレートの内部挙動に依存しており独立して再現・検証されていない。 | `src-tauri/src/autostart.rs` の `disable()`（99行目付近）、`unit-test-instructions.md` 「実際のログイン項目の登録・解除（ファイル書き込み）はテストしない」、`code-summary.md` 「追加の動作確認: plist が存在しない状態で debug バイナリに `--disable-autostart` を付けて実行」、`traceability.json` FR3.2 → `OK`/`main.rs` | Build and Test で、実際にインストール版 .app を一度起動して登録した状態と、まだ一度も起動していない未登録状態の両方から `--disable-autostart` を実行し、いずれも終了コード 0 になることを明示的に確認する。 |
| R-02 | Minor | `auto-launch` 0.5 の追加により `Cargo.lock` に `dirs`（既存 6.0.0 に加えて新たに 4.0.0）、`dirs-sys`（0.5.0 に加えて 0.3.7）、`redox_users`（0.5.2 に加えて 0.4.6）、`winreg`（0.55.0 に加えて 0.10.1）の重複バージョンが増える。`code-summary.md` は「既存エントリの削除・バージョン変更なし」とのみ記載し、この重複自体には触れていない。 | `git diff -- src-tauri/Cargo.lock`（`dirs-sys 0.3.7`・`redox_users 0.4.6`・`winreg 0.10.1` の新規追加と既存 `dirs-sys`/`redox_users`/`winreg` エントリの併存） | ブロッキングではないが、依存グラフの肥大化として認識のうえ承認する。将来的に `auto-launch` を更新する際にこの重複が解消されるか確認する。 |
| R-03 | Major | `traceability.json` は NFR1（起動時間）を `OK`／`src-tauri/src/autostart.rs` としているが、`code-summary.md` の「次工程で手動確認が必要な項目」リストに起動時間の確認は含まれていない（FR1.1/FR1.4、FR1.2/FR2.1/FR2.2、FR3.1/FR3.2 のみ）。加えて `requirements.md` 自身のレビュー（R-01, Major, 未対応）が NFR1 の「5秒以内」という数値と FR1.2 の「60秒以内」という数値の矛盾を指摘したまま解消されていない。このため NFR1 は自動テストも手動確認計画も持たずに `OK` と記録されている。 | `traceability.json` NFR1 → `OK`/`autostart.rs`、`code-summary.md` の手動確認リスト（NFR1 が不在）、`requirements.md` `## Review` R-01（未解消） | Build and Test の手動確認リストに NFR1 の起動時間確認を追加するか、少なくとも FR1.2 の 60 秒確認で代替する旨を明記する。承認前に requirements.md R-01（5秒 vs 60秒の矛盾）を解消しておくとより望ましい。 |

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| cargo build / cargo test | 未実行（本レビューのサンドボックスでは `plan-approval-guard` フックが `cargo`・`date` を含む大半のシェルコマンドをブロックしたため、独立した再実行はできなかった） | `code-summary.md` が報告する「7 passed / 0 failed」「warning 0件」はコード検査で妥当と判断できる範囲では整合しているが、独立検証はできていない点を承認者は認識すること |
| git diff (README.md / Cargo.toml / main.rs / Cargo.lock) | 実行済み・source-manifest.json と一致 | 変更範囲は宣言どおり Rust 側と README に閉じている |

### Summary

コードは計画・要件と概ね整合し、FR1.3（バンドル判定）・NFR2（既存挙動不変）・NFR3（ハンドラ外での登録）は実装とテストで確認できた。ただし FR3.2 の「未登録でも exit 0」という根幹の前提がサードパーティクレートの未検証の挙動に依存している点（R-01）と、NFR1 が自動・手動いずれの検証計画も持たないまま `OK` とされている点（R-03）は、Build and Test に進む前に人間が意識しておくべき論点。
