# Project-Level Rules

> Project-specific specialisation and corrections. Loaded after `org.md` and
> `team.md` as strict-additive guidance; contradictions with broader policy
> are rejected. Populated by practices-discovery and the self-learning loop.
>
> Use sparingly: most teams don't need a project layer. Reach for it
> only when this specific project needs stable, durable guidance beyond the
> team practice (for example, package-specific release checks or an additional
> regression suite for a legacy component).

## Way of Working

<!-- Project-specific specialisation. Example: -->
<!-- This monorepo requires package-scoped branch names and a package owner -->
<!-- review in addition to the team's normal merge policy. -->

## Walking Skeleton

<!-- Project-specific specialisation. Example: -->
<!-- The walking skeleton must exercise the legacy service adapter as well -->
<!-- as the new service boundary. -->

## Testing Posture

<!-- Project-specific specialisation. -->

- Minimal 戦略では統合・性能・セキュリティのテストコードを書かず、実機確認の手順書と実測記録（Target Verification Matrix）で代える。 (learned 2026-09-10) <!-- cid:260910-login-autostart:build-and-test:7ca51fec5dd25c264c559dfe91ad1e960ffc3f4bd09308dccb6a0433fe286e68 -->
## Deployment

<!-- Project-specific specialisation. -->

## Code Style

<!-- Project-specific specialisation. -->

## Tech Stack

<!-- Technology choices locked for this project. -->

- ログイン項目の登録は auto-launch クレート（0.5 系、LaunchAgent 方式）を直接使う。Tauri の autostart プラグイン・AppleScript・SMAppService は使わない（macOS 12 維持と権限ダイアログ回避のため）。 (learned 2026-09-10) <!-- cid:260910-login-autostart:code-generation:7d34097ed7dcec44819e3deed72306b41802adadb844035091e83175d7994b03 -->
## Decided

<!-- Decisions made in earlier stages that should not be re-asked. -->
<!-- Format: DECIDED: [decision] (Stage [slug], [date]) -->

## Scope Overrides

<!-- Custom scope rules for this project. -->

## Forbidden

<!-- Populated by practices-discovery affirmation gate. -->
<!-- Format: NEVER [behavior] (affirmed [date]) -->
<!-- Example: NEVER throw exceptions across service layer boundaries (affirmed 2026-05-17) -->

## Mandated

<!-- Populated by practices-discovery affirmation gate. -->
<!-- Format: ALWAYS [behavior] (affirmed [date]) -->
<!-- Example: ALWAYS use Result<T,E> for fallible operations in service layer (affirmed 2026-05-17) -->

## Corrections

<!-- Project-specific corrections from human feedback. -->
<!-- Format: NEVER/ALWAYS [behavior] (learned [date]) -->
- Minimal 深さの意図確認では質問を 5 問程度に絞る。個人利用の常駐ツールでは市場・報告頻度の問いを関係者の問いに畳み込む。 (learned 2026-09-10) <!-- cid:260910-login-autostart:intent-capture:19919652755024826b27c6e6bb109af41be9977e901673bca5a0183544311b9b -->
- このワークスペースは直下を単一リポジトリ any_transcribe として扱い、コード知識ベースは codekb/any_transcribe/ に置く。受領記録に --repo は付けない。 (learned 2026-09-10) <!-- cid:260910-login-autostart:reverse-engineering:041fb6347e7453f42789cffdb84fe310cb06501c6213a0dcf0d0c8a062ba93b5 -->
- コード知識ベースが未作成（NO_STORE）のときは再利用の確認を出さず、全体スキャンで進める。 (learned 2026-09-10) <!-- cid:260910-login-autostart:reverse-engineering:2be729befb8f0807d7580fbcb819d344700970e36f319783a6031ffa3eba2c24 -->
- 意図確認で決まった項目は要件工程で再質問せず、残った空白だけを問う。 (learned 2026-09-10) <!-- cid:260910-login-autostart:requirements-analysis:993d93d5f47748882b0c345036953f4bd7c36c75f99dd237703225e8c212c776 -->
- poc で設計工程を省くときは、要件を振る舞いと判定条件に留め、実現方式の選定は Code Generation で比較して決める。 (learned 2026-09-10) <!-- cid:260910-login-autostart:requirements-analysis:d866395e520e8528bfae9ed75b93a4974e4fbbb2317645a72d72445f85721344 -->
- 未署名の .app を再ビルドして差し替えたら、tccutil reset Accessibility / Microphone com.motoaki.anytranscribe で権限をリセットし、システム設定で付け直す手順を案内する。 (learned 2026-09-10) <!-- cid:260910-login-autostart:build-and-test:fa3b6447b256c63c635558e6012852933ae86245c7711868331c7ce8daab96d4 -->
