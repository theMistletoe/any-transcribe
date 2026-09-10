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

### macOS権限

- **マイク**: 初回録音時にダイアログが出るので許可
- **アクセシビリティ**(自動ペーストに必要): システム設定 > プライバシーとセキュリティ > アクセシビリティ で AnyTranscribe(開発中はターミナル)をON
  - 未許可でも書き起こし結果はクリップボードに入るので ⌘V で貼り付け可能

#### 再ビルドで .app を差し替えたとき

このアプリは署名していないため、`npm run build` で作り直した .app をインストール先に上書きすると、macOS が別のアプリとみなして**アクセシビリティとマイクの許可が失効します**(⇧⌘Space を押しても反応しない、貼り付けが効かない、といった症状になります)。

差し替えたら次の手順で付け直してください。

```bash
tccutil reset Accessibility com.motoaki.anytranscribe
tccutil reset Microphone com.motoaki.anytranscribe
```

1. 上のコマンドで許可の記録をリセットする
2. システム設定 > プライバシーとセキュリティ > アクセシビリティ で AnyTranscribe をON(一覧に残っている場合はいったんOFF→ON、無ければ「+」で `/Applications/AnyTranscribe.app` を追加)
3. アプリを再起動して ⇧⌘Space を押し、出てきたマイクのダイアログを許可

自動起動の登録は起動時に付け直されるので、この作業では触らなくて構いません。

## 自動起動

インストール版(`/Applications/AnyTranscribe.app` など)を一度起動すると、自動的に macOS のログイン項目に登録され、次回以降はログインするだけでメニューバーに常駐します。登録先は `~/Library/LaunchAgents/AnyTranscribe.plist` で、追加の権限やダイアログは不要です。

- 開発ビルド(`npm run dev` / `cargo build` のバイナリ)では登録されません
- 何度起動しても登録は 1 件のまま上書きされます

### 解除方法

次のどちらかで解除できます。

- **システム設定 > 一般 > ログイン項目** で AnyTranscribe をオフにする(macOS 13 以降は「バックグラウンドでの実行を許可」側に表示されます)
- ターミナルから解除フラグ付きで実行する:

  ```bash
  /Applications/AnyTranscribe.app/Contents/MacOS/any-transcribe --disable-autostart
  ```

  成功すると「自動起動を解除しました」と表示され、終了コード 0 で終了します。

**注意**: 解除後に .app を手動で起動すると、再びログイン項目に登録されます。自動起動を止めたままにしたい場合は、手動起動のたびに解除してください。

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
