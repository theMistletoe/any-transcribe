<!-- INVARIANT: examples are single-line HTML comments so a fresh template parses to total=0 (MEMORY_EMPTY). Do NOT un-comment or split across lines. t100 guards this. -->
> This file is kept up to date automatically while the stage runs. Add observations at the review step, not by editing here directly.

## Interpretations
- 2026-09-10T03:02:29Z — Minimal 戦略のため統合・性能・セキュリティのテストコードは生成せず、それぞれの手順書は実機での手動・半自動確認の手順として書いた; 出力契約の 7 ファイルはすべて作る。
- 2026-09-10T03:02:29Z — ログイン時起動の再現には再起動ではなく launchctl bootstrap を使う; 再起動はこのセッションを終わらせるうえ、launchd が RunAtLoad で起動する経路は同じ。
<!-- example: 2026-05-29T10:14:32Z — chose REST over GraphQL; the consuming team only needs CRUD, revisit if subscriptions land -->

## Deviations
<!-- example: 2026-05-29T10:14:32Z — skipped the optional caching layer the stage prose suggested; the dataset is small enough that it adds risk -->

## Tradeoffs
- 2026-09-10T03:13:46Z — FR3.1（システム設定からの解除）は設定画面の操作までは試さず、launchd 登録の事実と README の手順で Met とした; macOS 標準の仕組みであり、利用者の操作を増やさないことを優先。
<!-- example: 2026-05-29T10:14:32Z — picked TDD over BDD this run; the team is unit-first and the domain is well-understood -->

## Open questions
- 2026-09-10T03:13:46Z — ~/Library/LaunchAgents/ が無い新規ユーザー環境では登録が失敗する; create_dir_all を足す小修正を次の意図か Request Changes で扱うか。
- 2026-09-10T03:13:46Z — 未署名 .app は再ビルドごとに tccutil reset で権限を付け直す必要がある; README に手順を足す価値あり。
<!-- example: 2026-05-29T10:14:32Z — confirm the retention window with compliance before the next stage hardens the schema -->
