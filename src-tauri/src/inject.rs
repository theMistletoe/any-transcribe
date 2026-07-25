use std::time::Duration;

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// クリップボード経由でアクティブなアプリへテキストを貼り付ける。
///
/// 書き起こしテキストは意図的にクリップボードへ残す:
/// - セキュア入力欄などで合成キーが無視されても、⌘V で手動貼り付けできる
/// - 以前の内容の復元は非テキスト（画像・ファイル等）では原理的に不完全で、
///   貼り付け処理とのタイミング競合も起きるため行わない
pub fn paste_text(text: &str) -> Result<(), String> {
    let mut cb =
        arboard::Clipboard::new().map_err(|e| format!("クリップボードを開けません: {e}"))?;
    cb.set_text(text.to_string())
        .map_err(|e| format!("クリップボードへの書き込みに失敗: {e}"))?;

    // クリップボードの反映を待つ
    std::thread::sleep(Duration::from_millis(150));

    send_cmd_v().map_err(|e| {
        format!("自動貼り付けに失敗（テキストはコピー済みです。⌘Vで貼り付けできます）。システム設定 > プライバシーとセキュリティ > アクセシビリティ の許可を確認してください: {e}")
    })
}

fn send_cmd_v() -> Result<(), String> {
    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| format!("キー入力の初期化に失敗: {e:?}"))?;

    // macOS ではキーボードレイアウトに依存しない物理キーコードで V を送る
    #[cfg(target_os = "macos")]
    let v_key = Key::Other(9); // kVK_ANSI_V
    #[cfg(not(target_os = "macos"))]
    let v_key = Key::Unicode('v');

    enigo
        .key(Key::Meta, Direction::Press)
        .map_err(|e| format!("{e:?}"))?;
    let click = enigo.key(v_key, Direction::Click);
    let release = enigo.key(Key::Meta, Direction::Release);
    click.map_err(|e| format!("{e:?}"))?;
    release.map_err(|e| format!("{e:?}"))?;
    Ok(())
}
