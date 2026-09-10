# Requirements — ログイン時の自動起動

## Intent Analysis

利用者（開発者本人）は、Mac にログインするたびに AnyTranscribe を手動で起動するのを忘れ、使いたい瞬間に ⇧⌘Space が効かないことに困っている。目標は「ログイン後に何もしなくても常駐していて、⇧⌘Space で音声入力できる」状態を作ることであり、切替 UI や通知の追加は求められていない（`ideation/intent-capture/intent-statement.md` の Problem Statement、Initial Scope Signal、SM-1/SM-2）。

既存コードには自動起動の仕組みが存在せず、完全な新規追加となる（`codekb/any_transcribe/business-overview.md` の Intent Context）。差し込み点はプラグイン登録チェーン、`setup` クロージャ、トレイメニューの 3 箇所に集約されており（`codekb/any_transcribe/architecture.md` の Intent-Relevant Insertion Points）、変更対象は `src-tauri/src/main.rs` を中心とする単一クレートに閉じる（`codekb/any_transcribe/code-structure.md` の Repository Layout / Entry Points）。

- **要求の種別**: 既存アプリへの機能追加（enhancement）
- **範囲**: 単一コンポーネント（`AppBootstrap` と CLI 入口）
- **複雑さ**: 単純。深さは Minimal

## Functional Requirements

### FR1. ログイン時の自動起動

- **FR1.1** インストール版の AnyTranscribe.app が起動されたとき、アプリは自身を macOS のログイン項目として登録する。判定: 登録後に「システム設定 > 一般 > ログイン項目」に AnyTranscribe が表示される。（出典: Q1、intent-statement SM-1）
- **FR1.2** 登録済みの状態で Mac を再起動してログインし直すと、利用者が何も操作しなくても AnyTranscribe がメニューバーに常駐し、⇧⌘Space で録音を開始できる。判定: 再起動 1 回の手動確認で、ログイン後 60 秒以内にトレイアイコンが表示され、⇧⌘Space で録音が始まる。（出典: intent-statement SM-1）
- **FR1.3** 登録はインストール版の .app（バンドル識別子 `com.motoaki.anytranscribe`）に対してのみ行い、開発ビルド（`npm run dev` / `cargo build` の debug バイナリ）の起動では登録しない。判定: debug バイナリを起動してもログイン項目が追加されない。（出典: Q1、architecture.md の設計時に確認すべき制約）
- **FR1.4** 登録はすでに登録済みの場合も含めて何度実行しても安全であり、重複した項目を作らない。判定: .app を 3 回起動してもログイン項目は 1 件のまま。（出典: Q1「起動したら自動で登録」の帰結）

### FR2. ログイン時起動の振る舞い

- **FR2.1** ログイン時の自動起動後の見え方は現在の通常起動と同じとする。メニューバーへの常駐と、起動直後の短い「ready」オーバーレイ表示のみで、ウィンドウや通知は出さない。判定: 自動起動後にオーバーレイ以外のウィンドウ・通知が表示されない。（出典: intent-statement SM-2、Q2）
- **FR2.2** ログイン時起動で API キーが見つからない場合の振る舞いは現状どおりとする。常駐は継続し、ホットキー押下時にエラーを表示する。判定: 設定ファイルを退避した状態で自動起動しても常駐し、⇧⌘Space 押下でエラーオーバーレイが出る。（出典: Q3）

### FR3. 解除手段

- **FR3.1** 利用者は「システム設定 > 一般 > ログイン項目」から AnyTranscribe を外すことで自動起動を解除できる。判定: 設定から外したあと再ログインしても起動しない。（出典: Q4）
- **FR3.2** アプリ側にもコマンドラインのフラグによる解除手段を用意する。判定: 解除フラグ付きで実行するとログイン項目から AnyTranscribe が消え、終了コード 0 で終了する。（出典: Q4）
- **FR3.3** FR3.1 または FR3.2 で解除したあと、利用者が .app を手動で起動すると FR1.1 により再登録される。この挙動は README に明記する。判定: README に解除方法と再登録の注意が記載されている。（出典: Q1 と Q4 の組み合わせから導出）

## Non-Functional Requirements

- **NFR1 起動時間**: ログイン項目からの起動で、トレイアイコンが表示されるまでの時間は通常起動と同等（体感で差がない、目安として 5 秒以内）とする。（出典: FR1.2 の判定条件から派生）
- **NFR2 既存機能の非退行**: 自動起動の追加によって、ホットキー録音・書き起こし・自動貼り付け・CLI セルフテスト（`--transcribe-file`）の挙動を変えない。判定: 変更後に `cargo build` が通り、`--transcribe-file` の手動確認と通常起動の手動確認が変更前と同じ結果になる。（出典: business-overview.md の Key Functionality、org.md Testing Posture の「既存スイートは green のまま」）
- **NFR3 安定性の制約**: トレイメニューやショートカットのハンドラ内で同期的に重い処理やプラグインの再入を行わない既存の規約を守る。（出典: architecture.md の Intent-Relevant Insertion Points）
- **NFR4 セキュリティ**: API キーの置き場所や読み込み方法は変更しない。ログイン項目の登録に権限昇格や追加のシステム権限を必要としない。（出典: business-overview.md の Users and Operating Context、construction 方針）
- **NFR5 対応 OS**: 現在の `minimumSystemVersion` 12.0 を維持する。採用する登録方式がこれを引き上げる場合は設計時に明示する。（出典: architecture.md の設計時に確認すべき制約）

## Constraints

- 変更は Rust 側（`src-tauri/`）に閉じ、フロントエンドの `ui/index.html` には手を入れない。（code-structure.md）
- テスト・lint・CI が存在しないため、検証は `cargo build` とインストール版での手動確認（再起動 1 回）を最低ラインとする。（`codekb/any_transcribe/code-quality-assessment.md`）
- 署名・公証は設定されていない。未署名の .app でもログイン項目登録が機能することを前提とし、機能しない場合は設計で代替を検討する。（architecture.md）
- 設定は起動時に一度だけ読まれる。ログイン時起動では `~/.config/anytranscribe/.env` と `~/.anytranscribe.env` だけが有効な経路である。（`codekb/any_transcribe/dependencies.md` の Configuration Inputs）

## Assumptions

- 利用者は README の案内どおり `~/.config/anytranscribe/.env` に API キーを置いている。intent-statement で受け入れた前提（ログイン直後の書き起こしも手動起動時と同じように完了する）はこの配置に依存する。[assumption]
- 「インストール版」はビルドで生成された .app を `/Applications` などに配置して起動したものを指し、release ビルドかつバンドル内から実行されていることで判別できる。[assumption]

## Out of Scope

- トレイメニューでの自動起動 ON/OFF 切替（intent-statement: 求められていない）
- 起動通知やウィンドウ表示の追加（intent-statement SM-2）
- .app / .dmg の再ビルドと再インストールの手順整備（intent-capture Q5）
- 他の常駐まわりの改善（起動時の権限確認など）（intent-capture Q5）
- CI や自動テスト基盤の新設（poc の範囲外）

## Open Questions

- 登録方式（Tauri のプラグイン、LaunchAgent、SMAppService など）の選定は Code Generation で決める。FR1.3 の「開発ビルドでは登録しない」判定方法と NFR5 の OS 下限への影響をその際に確認する。
- FR3.2 の解除フラグ名（例: `--disable-autostart`）は Code Generation で確定し、README に反映する。

## Review

**Verdict:** READY
**Reviewer:** aidlc-product-lead-agent
**Date:** 2026-09-10T02:15:47Z
**Iteration:** 1

### Findings

| ID | Severity | Finding | Evidence | Suggested action |
|---|---|---|---|---|
| R-01 | Major | NFR1 は FR1.2 が定めた合否基準（ログイン後 60 秒以内にトレイアイコンが表示される）と同じ事象に対して、別の未検証の数値（「目安として5秒以内」）を新たに導入している。この5秒という値はどの Q&A 回答にも intent-statement にも出典がなく、「体感で差がない」という曖昧語と併記されているため、どちらが実際の合否基準なのか判断できない。 | `requirements.md` NFR1「トレイアイコンが表示されるまでの時間は通常起動と同等（体感で差がない、目安として5秒以内）とする」／同 FR1.2「ログイン後60秒以内にトレイアイコンが表示され」 | どちらか一方の数値に統一するか、NFR1 を「FR1.2の60秒基準に加えて、体感遅延がないことを目視確認する」等に書き換えて矛盾をなくす。出典がない5秒の目安は、根拠となる回答を明示するか削除する。 |
| R-02 | Minor | NFR3（「トレイメニューやショートカットのハンドラ内で同期的に重い処理やプラグインの再入を行わない」）に明確な pass/fail 判定基準がない。他のFR/NFRは判定方法を明示しているが、NFR3 は既存規約への言及のみで検証手段が書かれていない。 | `requirements.md` NFR3 の全文（「判定:」の記述がない） | 「コードレビューで該当ハンドラに同期的な重い処理がないことを確認する」等、検証可能な判定基準を追記する。 |
| R-03 | Minor | FR3.3（README に解除と再登録の関係を明記する）は「Q1とQ4の組み合わせから導出」と自己申告どおり、Q&A のどの回答にも直接現れない新しい成果物（ドキュメント更新義務）を要件として追加している。誤りではないが、意図確認・Q&A に直接の origin がない推論由来の要件である。 | `requirements.md` FR3.3「（出典: Q1 と Q4 の組み合わせから導出）」 | 承認前に、この README 追記要件を人間に確認事項として明示するか、Constraints/Assumptions ではなく推論由来である旨を承認ゲートで一言添える。 |

### Summary

要件全体はよく構造化され、FR/NFRのほぼ全項目に判定可能な合否基準と出典が付いている点は評価できる。ただしNFR1がFR1.2と矛盾しうる未出典の数値目標を持ち込んでいる点（R-01）は、承認前に人間が確認すべき最も重要な論点。NFR3の検証基準欠落とFR3.3の推論由来の追加要件は軽微だが、承認時に留意されたい。
