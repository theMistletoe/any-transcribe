# Cross-Unit Traceability — ログイン時の自動起動

作業単位は 1 つ（Unit 分割なし）。`inception/requirements-analysis/requirements.md` の全 FR / NFR を `construction/code-generation/traceability.json` と照合した。ユーザーストーリー工程は省略しているため AC はない。

## Verdict

**PASS** — 14 件すべてが `OK` で、対象ファイルはすべて存在する。未カバーの要素はない。

## Coverage

| ID | Status | Owning Stage | Target | File exists | Build and Test での検証 |
|---|---|---|---|---|---|
| FR1.1 | OK | code-generation | src-tauri/src/autostart.rs | yes | 実機確認 1 |
| FR1.2 | OK | code-generation | src-tauri/src/main.rs | yes | 実機確認 6, 7 |
| FR1.3 | OK | code-generation | src-tauri/src/autostart.rs | yes | ユニットテスト 4 件、実機確認 3 |
| FR1.4 | OK | code-generation | src-tauri/src/autostart.rs | yes | 実機確認 2 |
| FR2.1 | OK | code-generation | src-tauri/src/main.rs | yes | 実機確認 7 |
| FR2.2 | OK | code-generation | src-tauri/src/main.rs | yes | 実機確認 4 |
| FR3.1 | OK | code-generation | README.md | yes | 実機確認 8 |
| FR3.2 | OK | code-generation | src-tauri/src/main.rs | yes | ユニットテスト 1 件、実機確認 5 |
| FR3.3 | OK | code-generation | README.md | yes | README 目視（自動起動節に解除と再登録の注意あり） |
| NFR1 | OK | code-generation | src-tauri/src/autostart.rs | yes | 実機確認 6 |
| NFR2 | OK | code-generation | src-tauri/src/autostart.rs | yes | ユニットテスト 2 件、実機確認 9 |
| NFR3 | OK | code-generation | src-tauri/src/main.rs | yes | 実機確認 10 |
| NFR4 | OK | code-generation | src-tauri/src/autostart.rs | yes | 実機確認 11 |
| NFR5 | OK | code-generation | src-tauri/Cargo.toml | yes | 実機確認 12 |

## Uncovered

None.
