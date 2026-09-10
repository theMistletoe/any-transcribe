//! ログイン時の自動起動（macOS ログイン項目）の登録・解除。
//!
//! `auto-launch` クレートの LaunchAgent 方式（`~/Library/LaunchAgents/` に plist を
//! 書く）を使う。登録対象はインストール版 .app 内の実行ファイルのみで、開発ビルドや
//! バンドル外のバイナリでは登録しない。判定と引数解釈は純粋関数として切り出し、
//! 実際のファイル書き込みは `enable_if_bundled` / `disable` に閉じ込める。

use std::path::{Component, Path};

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

/// LaunchAgent の plist 名（`~/Library/LaunchAgents/AnyTranscribe.plist`）に使うアプリ名。
const APP_NAME: &str = "AnyTranscribe";

/// コマンドライン引数から決まる起動時の動作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    /// 通常の常駐起動。
    Run,
    /// 既存のセルフテスト（`--transcribe-file <path>`）。値は書き起こす音声ファイルのパス。
    TranscribeFile(String),
    /// ログイン項目の解除（`--disable-autostart`）。
    DisableAutostart,
}

/// コマンドライン引数（`std::env::args()` の全要素）を起動時の動作に振り分ける。
pub fn parse_cli(args: &[String]) -> CliAction {
    // 既存の `--transcribe-file` 判定はそのまま維持する（引数が足りなければ通常起動）。
    if args.len() >= 3 && args[1] == "--transcribe-file" {
        return CliAction::TranscribeFile(args[2].clone());
    }
    if args.len() >= 2 && args[1] == "--disable-autostart" {
        return CliAction::DisableAutostart;
    }
    CliAction::Run
}

/// 実行ファイルのパスが `<名前>.app/Contents/MacOS/<バイナリ>` の形（.app バンドル内）かを返す。
pub fn is_bundled_app(exe: &Path) -> bool {
    let parts: Vec<&std::ffi::OsStr> = exe
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s),
            _ => None,
        })
        .collect();
    parts.windows(4).any(|w| {
        w[0].to_string_lossy().ends_with(".app") && w[1] == "Contents" && w[2] == "MacOS"
    })
}

/// ログイン項目として登録すべきかを返す。開発（debug）ビルド、または .app 外の実行では偽。
pub fn should_register(exe: &Path, debug_build: bool) -> bool {
    !debug_build && is_bundled_app(exe)
}

/// 実行ファイルのパスから LaunchAgent 方式の `AutoLaunch` を構築する。
fn launcher(exe: &Path) -> Result<AutoLaunch, String> {
    let app_path = exe
        .to_str()
        .ok_or_else(|| format!("実行ファイルのパスを UTF-8 として扱えません: {}", exe.display()))?;
    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(app_path)
        .set_use_launch_agent(true)
        .build()
        .map_err(|e| format!("自動起動の設定を構築できません: {e}"))
}

/// 現在の実行ファイルのパスを返す。
fn current_exe() -> Result<std::path::PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("実行ファイルのパスを取得できません: {e}"))
}

/// インストール版 .app からの release 起動なら自身をログイン項目に登録する。
///
/// 戻り値: 登録対象外（開発ビルド・バンドル外）なら `Ok(None)`、登録を行ったら
/// `Ok(Some(登録後に有効か))`。plist は毎回上書きされるため何度呼んでも重複しない。
pub fn enable_if_bundled() -> Result<Option<bool>, String> {
    let exe = current_exe()?;
    if !should_register(&exe, cfg!(debug_assertions)) {
        return Ok(None);
    }
    let auto = launcher(&exe)?;
    auto.enable()
        .map_err(|e| format!("ログイン項目の登録に失敗しました: {e}"))?;
    let enabled = auto
        .is_enabled()
        .map_err(|e| format!("ログイン項目の状態を確認できません: {e}"))?;
    Ok(Some(enabled))
}

/// ログイン項目の登録を解除する。未登録の場合も成功として扱う。
pub fn disable() -> Result<(), String> {
    let exe = current_exe()?;
    launcher(&exe)?
        .disable()
        .map_err(|e| format!("ログイン項目の解除に失敗しました: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    // FR1.3: インストール版 .app 内の実行ファイルはバンドル内と判定される
    #[test]
    fn bundled_app_path_is_detected() {
        let exe = PathBuf::from("/Applications/AnyTranscribe.app/Contents/MacOS/any-transcribe");
        assert!(is_bundled_app(&exe));
    }

    // FR1.3: 開発ビルド（target/debug）のバイナリはバンドル外
    #[test]
    fn debug_binary_path_is_not_bundled() {
        let exe = PathBuf::from("/Users/dev/any_transcribe/src-tauri/target/debug/any-transcribe");
        assert!(!is_bundled_app(&exe));
    }

    // FR1.3: バンドル化されていない release バイナリもバンドル外
    #[test]
    fn release_binary_outside_bundle_is_not_bundled() {
        let exe =
            PathBuf::from("/Users/dev/any_transcribe/src-tauri/target/release/any-transcribe");
        assert!(!is_bundled_app(&exe));
    }

    // FR1.3: .app 内でも debug ビルドなら登録しない。release かつ .app 内なら登録する
    #[test]
    fn debug_build_never_registers() {
        let exe = PathBuf::from("/Applications/AnyTranscribe.app/Contents/MacOS/any-transcribe");
        assert!(!should_register(&exe, true));
        assert!(should_register(&exe, false));
    }

    // FR3.2: 解除フラグは解除アクションに振り分けられる
    #[test]
    fn disable_flag_is_parsed() {
        let action = parse_cli(&args(&["any-transcribe", "--disable-autostart"]));
        assert_eq!(action, CliAction::DisableAutostart);
    }

    // NFR2: 既存のセルフテストフラグは従来どおりパス付きで解釈される
    #[test]
    fn existing_selftest_flag_still_parsed() {
        let action = parse_cli(&args(&["any-transcribe", "--transcribe-file", "x.wav"]));
        assert_eq!(action, CliAction::TranscribeFile("x.wav".to_string()));
    }

    // NFR2: 引数なしは通常起動
    #[test]
    fn no_args_runs_app() {
        let action = parse_cli(&args(&["any-transcribe"]));
        assert_eq!(action, CliAction::Run);
    }
}
