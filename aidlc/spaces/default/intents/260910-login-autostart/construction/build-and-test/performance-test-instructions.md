# Performance Test Instructions — ログイン時の自動起動

## 方針

テスト戦略は Minimal で、負荷・スループットに関する要件はない。性能に関する唯一の目標は NFR1（ログイン項目からの起動でトレイアイコンが表示されるまでの時間が通常起動と同等）であり、負荷試験ではなく起動時間の実測で確認する。

## 起動時間の実測

1. アプリを終了する
2. `date +%s.%N` で開始時刻を記録し、`launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/AnyTranscribe.plist` を実行する
3. `pgrep -f AnyTranscribe.app/Contents/MacOS/any-transcribe` が結果を返すまでの経過秒数を記録する（プロセス起動）
4. メニューバーにアイコンが出た時刻を目視で記録する（トレイ表示）
5. 比較対象として、Finder から通常起動したときの同じ 2 つの時間を記録する

判定: ログイン項目経由の値が通常起動と同等（体感で差がない）であり、FR1.2 の 60 秒以内を満たすこと。実測値は `test-results.md` に記録する。
