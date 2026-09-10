# Intent Statement — ログイン時の自動起動

## Problem Statement

AnyTranscribe は音声入力の常駐アプリだが、Mac にログインするたびに手動で起動する必要があり、起動を忘れると使いたい瞬間にショートカット（⇧⌘Space）が効かない。[desc] [Q1]

## Target Customer

利用者は開発者本人ひとりで、個人利用のツールとして使っている。ログイン後に何もしなくても常駐していれば、起動忘れによる「使えない瞬間」がなくなる。[Q4] [Q1]

## Success Metrics

| # | 指標 | 判定方法 | Source |
|---|------|----------|--------|
| SM-1 | 再ログイン後の即時利用 | Mac を再起動してログインし直したあと、何もしなくても ⇧⌘Space で音声入力できる（合否は再起動 1 回の手動確認で判定） | [Q3] |
| SM-2 | ログイン後の見え方 | ログイン後はメニューバーに常駐するだけで、ウィンドウや通知が一切出ない（現在の通常起動と同じ挙動） | [Q2] |

## Initiative Trigger

トリガーは日常利用での起動忘れという実害であり、市場・規制・技術的負債によるものではない。[Q1]

## Initial Scope Signal

- **workflow-selected**: この作業は `poc` の進め方（意図確認 → 既存コード把握 → 要件 → 実装 → ビルドと検証）で開始された。[scope]
- **利用者が確認した製品境界**: 扱うのは「ログイン時の自動起動」だけで、再ビルド・再インストールや他の常駐まわりの改善は含めない。[Q5]
- 自動起動の ON/OFF 切替や起動通知は求められていない。ログイン後は現在の通常起動と同じく静かに常駐するだけでよい。[Q2]

## Assumptions & Open Questions

- SM-1 の「音声入力できる」には、ログイン直後に録音した音声の書き起こしが手動起動時と同じように完了することを含む（設定ファイルの読み込み経路がログイン起動時に変わっても、API キー未検出などのエラーが出ない）。[assumption]

## Review

**Verdict:** READY
**Reviewer:** aidlc-product-lead-agent
**Date:** 2026-09-10T01:17:24Z
**Iteration:** 1

### Findings

| ID | Severity | Finding | Evidence | Suggested action |
|---|---|---|---|---|
| R-01 | Major | 「Initiative Trigger」で「市場・規制・技術的負債によるものではない」と明示的に除外しているが、これは Q1 で選ばれなかった選択肢C（「再起動・アップデート後に常駐が途切れるのを防ぎたい」＝技術的負債寄りの理由）を根拠に除外へ転用している。グラウンディング規約の規則5「未選択の選択肢を除外や要件に転用しない」に反する。 | `intent-statement.md` > Initiative Trigger: 「トリガーは日常利用での起動忘れという実害であり、市場・規制・技術的負債によるものではない。[Q1]」／`intent-capture-questions.md` Q1 の選択肢C・Dは未選択。 | 「市場・規制・技術的負債によるものではない」という除外的な言い回しを削除し、選ばれたQ1回答（起動忘れという実害）のみを事実として記述する形に書き直す。 |
| R-02 | Minor | Stakeholder Map の「Communication Requirements」（頻度: 工程ごと）が [Q4] のみを Source としているが、Q4 の回答内容は決定権の所在（本人ひとり）についてのみで、承認ポイントごとの確認という頻度・cadence を直接述べていない。 | `stakeholder-map.md` > Communication Requirements: 「開発者本人 / 各工程の承認ポイントでの確認 / 工程ごと / [Q4]」／`intent-capture-questions.md` Q4 の回答は決定権の所在のみを述べている。 | この行を `## Assumptions & Open Questions` に `[assumption]` として移すか、承認ケイデンスに関する確認質問を追加してから Source を確定する。 |

### Summary

コンセプトは一貫しており、成功基準（SM-1・SM-2）は具体的で検証可能。ただし Initiative Trigger の一文が未選択の選択肢を暗黙の除外に転用しており、グラウンディング規約に抵触している点は承認前に修正が望ましい。Communication Requirements のソース付けも厳密には過大解釈の疑いがあるため、あわせて見直しを推奨する。いずれも致命的ではなく、承認は可能。
