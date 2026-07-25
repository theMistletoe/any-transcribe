# AnyTranscribe

どのアプリでも **⇧⌘Space** を押すだけで音声入力できる macOS 常駐アプリ。
録音 → OpenAI (`gpt-4o-transcribe`) で高精度書き起こし → カーソル位置へ自動ペースト。

## 使い方

1. **⇧⌘Space** … 録音開始(画面下部にオーバーレイが出ます)
2. 話す
3. **⇧⌘Space** … 確定 → 書き起こし → アクティブなアプリに自動入力
   - **Esc** … 録音キャンセル
4. メニューバーのマイクアイコンから開始/終了も可能

## セットアップ

### APIキー

プロジェクト直下の `.env` に記載(`OPENAI_API_KEY` / `OPEN_AI_API_KEY` どちらでも可):

```
OPENAI_API_KEY=sk-...
```

インストール版(.app)から使う場合はこちらに置く:

```bash
mkdir -p ~/.config/anytranscribe && cp .env ~/.config/anytranscribe/.env
```

### macOS権限(初回のみ)

- **マイク**: 初回録音時にダイアログが出るので許可
- **アクセシビリティ**(自動ペーストに必要): システム設定 > プライバシーとセキュリティ > アクセシビリティ で AnyTranscribe(開発中はターミナル)をON
  - 未許可でも書き起こし結果はクリップボードに入るので ⌘V で貼り付け可能

## 開発

```bash
npm install
npm run dev        # 開発起動
npm run build      # .app / .dmg を生成 (src-tauri/target/release/bundle/)
```

## 設定(.env で変更可能)

| 変数 | 既定値 | 説明 |
|---|---|---|
| `OPENAI_API_KEY` | – | APIキー(必須。`OPEN_AI_API_KEY` でも可) |
| `OPENAI_TRANSCRIBE_MODEL` | `gpt-4o-transcribe` | 書き起こしモデル(`whisper-1` 等も可) |
| `OPENAI_TRANSCRIBE_LANGUAGE` | 自動判定 | `ja` などISO-639-1で固定可 |
| `OPENAI_TRANSCRIBE_PROMPT` | – | 専門用語などのヒントテキスト |
| `ANY_TRANSCRIBE_SHORTCUT` | `Shift+Cmd+Space` | グローバルショートカット |
| `OPENAI_BASE_URL` | `https://api.openai.com/v1` | APIエンドポイント |

## 仕組み・仕様

- Tauri v2(Rust)。Dockに出ない常駐型(メニューバー+オーバーレイ)
- cpal でマイク録音 → 16kHzモノラルWAVに変換してアップロード
- クリップボード経由で ⌘V を自動送出して入力
  - **書き起こしテキストはクリップボードに残ります**(以前の内容は上書き)。
    パスワード欄など自動貼り付けが効かない場所でも ⌘V で貼り付けできます
- 無音の録音(マイク権限拒否・ミュート時など)はAPIに送らずエラー表示
- 最長10分で自動確定。録音中は Esc キーがキャンセル用に専有されます

## 動作確認CLI

```bash
./src-tauri/target/debug/any-transcribe --transcribe-file test.wav
```
