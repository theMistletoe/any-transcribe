#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod config;
mod inject;
mod transcribe;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, Emitter, LogicalPosition, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const MAX_SECONDS: f64 = 600.0;
const WIN_W: f64 = 320.0;
const WIN_H: f64 = 84.0;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Idle,
    Recording,
    Busy,
}

struct AppState {
    phase: Mutex<Phase>,
    started: Mutex<Option<Instant>>,
    recorder: audio::Recorder,
    cfg: Result<config::Config, String>,
    main_shortcut: Shortcut,
    shortcut_display: String,
    /// 録音セッションの世代。古いレベル送信タスクや自動確定の誤発火を防ぐ。
    session: AtomicU64,
    /// ステータス表示の世代。古い自動非表示タイマーが新しい表示を隠すのを防ぐ。
    status_gen: AtomicU64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match autostart::parse_cli(&args) {
        autostart::CliAction::TranscribeFile(path) => {
            selftest(&path);
            return;
        }
        autostart::CliAction::DisableAutostart => match autostart::disable() {
            Ok(()) => {
                println!("自動起動を解除しました");
                return;
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        autostart::CliAction::Run => {}
    }

    let cfg = config::load();
    let configured = config::shortcut_string();
    let (main_shortcut, shortcut_display) = match configured.parse::<Shortcut>() {
        Ok(s) => (s, prettify(&configured)),
        Err(_) => {
            eprintln!("ANY_TRANSCRIBE_SHORTCUT '{configured}' を解釈できないため既定値を使います");
            (
                Shortcut::new(Some(Modifiers::META | Modifiers::SHIFT), Code::Space),
                "⇧⌘Space".to_string(),
            )
        }
    };

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed
                        && *shortcut == app.state::<AppState>().main_shortcut
                    {
                        on_hotkey(app);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            app.manage(AppState {
                phase: Mutex::new(Phase::Idle),
                started: Mutex::new(None),
                recorder: audio::Recorder::new(),
                cfg,
                main_shortcut,
                shortcut_display,
                session: AtomicU64::new(0),
                status_gen: AtomicU64::new(0),
            });

            // インストール版 .app の起動時にログイン項目へ登録する（開発ビルドでは何もしない）。
            // 登録失敗は起動を止める理由にならないため、警告を出して続行する。
            match autostart::enable_if_bundled() {
                Ok(Some(_)) | Ok(None) => {}
                Err(e) => eprintln!("{e}（起動は続行します）"),
            }

            app.global_shortcut().register(main_shortcut)?;
            setup_tray(app)?;

            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_ignore_cursor_events(true);
            }
            Ok(())
        })
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let app = webview.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    let st = app.state::<AppState>();
                    match &st.cfg {
                        Err(e) => {
                            let msg = e.clone();
                            show_status(&app, "error", &msg, Some(8000));
                        }
                        Ok(_) => {
                            let hint = st.shortcut_display.clone();
                            show_status(&app, "ready", &format!("{hint} で音声入力"), Some(2600));
                        }
                    }
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn selftest(path: &str) {
    let cfg = match config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("CONFIG ERROR: {e}");
            std::process::exit(2);
        }
    };
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("READ ERROR: {e}");
            std::process::exit(2);
        }
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    match rt.block_on(transcribe::transcribe(&cfg, bytes)) {
        Ok(text) => println!("{text}"),
        Err(e) => {
            eprintln!("TRANSCRIBE ERROR: {e}");
            std::process::exit(1);
        }
    }
}

/// ショートカット押下（またはトレイメニュー）で呼ばれるトグル。
/// グローバルショートカットのハンドラはプラグイン内部のロックを保持したまま
/// 呼ばれるため、ここでは状態遷移だけ行い、実処理（録音開始・停止、
/// Escの登録/解除）はすべて非同期タスクに逃がす。
fn on_hotkey(app: &AppHandle) {
    let st = app.state::<AppState>();
    let mut phase = st.phase.lock().unwrap();
    match *phase {
        Phase::Idle => {
            if let Err(e) = &st.cfg {
                let msg = e.clone();
                drop(phase);
                show_status(app, "error", &msg, Some(6000));
                return;
            }
            *phase = Phase::Busy;
            drop(phase);
            start_recording(app.clone());
        }
        Phase::Recording => {
            *phase = Phase::Busy;
            drop(phase);
            finish_and_paste(app.clone());
        }
        Phase::Busy => {}
    }
}

/// 録音中のセッションが `session` のままであれば確定処理へ移る（自動確定用）。
fn finish_if_recording(app: &AppHandle, session: u64) {
    let st = app.state::<AppState>();
    let mut phase = st.phase.lock().unwrap();
    if *phase == Phase::Recording && st.session.load(Ordering::SeqCst) == session {
        *phase = Phase::Busy;
        drop(phase);
        finish_and_paste(app.clone());
    }
}

fn start_recording(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let recorder = app.state::<AppState>().recorder.clone();
        let res = tauri::async_runtime::spawn_blocking(move || recorder.start()).await;
        let err = match res {
            Ok(Ok(())) => None,
            Ok(Err(e)) => Some(e),
            Err(e) => Some(format!("内部エラー: {e}")),
        };
        let st = app.state::<AppState>();
        if let Some(e) = err {
            // 開始タイムアウト後にストリームが遅れて成立した場合に備えて
            // Cancel を送っておく（ワーカーはコマンドを順番に処理するため、
            // 遅延した Start の後に必ず届き、迷子のストリームを破棄できる）。
            st.recorder.cancel();
            *st.phase.lock().unwrap() = Phase::Idle;
            show_status(&app, "error", &format!("録音を開始できません: {e}"), Some(6000));
            return;
        }
        let session = st.session.fetch_add(1, Ordering::SeqCst) + 1;
        *st.phase.lock().unwrap() = Phase::Recording;
        *st.started.lock().unwrap() = Some(Instant::now());
        let hint = st.shortcut_display.clone();
        show_status(&app, "recording", &hint, None);
        register_escape(&app);
        spawn_level_emitter(app.clone(), session);
    });
}

fn finish_and_paste(app: AppHandle) {
    show_status(&app, "transcribing", "", None);
    tauri::async_runtime::spawn(async move {
        unregister_escape(&app);
        let recorder = app.state::<AppState>().recorder.clone();
        let stopped = tauri::async_runtime::spawn_blocking(move || recorder.stop()).await;

        let result: Result<String, String> = match stopped {
            Ok(Ok(wav)) => match &app.state::<AppState>().cfg {
                Ok(cfg) => match transcribe::transcribe(cfg, wav).await {
                    Ok(text) if text.is_empty() => Err("音声を認識できませんでした".into()),
                    Ok(text) => {
                        let t = text.clone();
                        match tauri::async_runtime::spawn_blocking(move || inject::paste_text(&t))
                            .await
                        {
                            Ok(Ok(())) => Ok(text),
                            Ok(Err(e)) => Err(e),
                            Err(e) => Err(format!("内部エラー: {e}")),
                        }
                    }
                    Err(e) => Err(e),
                },
                Err(e) => Err(e.clone()),
            },
            Ok(Err(e)) => Err(e),
            Err(e) => Err(format!("内部エラー: {e}")),
        };

        // 表示してから Idle に戻す（逆順だと、隙間で始まった新しい録音の
        // 表示をこの古いステータスが上書きしうる）
        match &result {
            Ok(text) => show_status(&app, "done", &preview(text), Some(1600)),
            Err(e) => show_status(&app, "error", e, Some(6000)),
        }
        set_idle(&app);
    });
}

fn cancel_recording(app: &AppHandle) {
    let st = app.state::<AppState>();
    {
        let mut phase = st.phase.lock().unwrap();
        if *phase != Phase::Recording {
            return;
        }
        // クリーンアップ完了まで Busy を維持する。Idle に戻すのを
        // 遅延タスクの最後にしないと、即座の再録音とクリーンアップが
        // 競合してオーバーレイ非表示や Esc 解除が新セッションに当たる。
        *phase = Phase::Busy;
    }
    st.session.fetch_add(1, Ordering::SeqCst);
    st.recorder.cancel();
    *st.started.lock().unwrap() = None;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        unregister_escape(&app);
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.hide();
        }
        *app.state::<AppState>().phase.lock().unwrap() = Phase::Idle;
    });
}

fn set_idle(app: &AppHandle) {
    let st = app.state::<AppState>();
    *st.phase.lock().unwrap() = Phase::Idle;
    *st.started.lock().unwrap() = None;
}

/// 録音中だけ有効な Esc キャンセル。
/// ハンドラ内から呼ぶとプラグインのロックを再取得してデッドロックするため、
/// 必ず非同期タスク上（ハンドラの外）から登録/解除すること。
fn register_escape(app: &AppHandle) {
    let _ = app.global_shortcut().on_shortcut("Escape", |app, _s, event| {
        if event.state() == ShortcutState::Pressed {
            cancel_recording(app);
        }
    });
}

fn unregister_escape(app: &AppHandle) {
    let _ = app.global_shortcut().unregister("Escape");
}

/// 録音中、120ms ごとに入力レベルと経過秒を UI へ送る。上限時間で自動確定。
fn spawn_level_emitter(app: AppHandle, session: u64) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(120)).await;
            let st = app.state::<AppState>();
            if st.session.load(Ordering::SeqCst) != session {
                break;
            }
            let (is_recording, elapsed) = {
                let phase = st.phase.lock().unwrap();
                let started = st.started.lock().unwrap();
                (
                    *phase == Phase::Recording,
                    started.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0),
                )
            };
            if !is_recording {
                break;
            }
            let level = st.recorder.level();
            let _ = app.emit("level", json!({ "level": level, "elapsed": elapsed }));
            if elapsed > MAX_SECONDS {
                finish_if_recording(&app, session);
                break;
            }
        }
    });
}

fn show_status(app: &AppHandle, state: &str, message: &str, autohide_ms: Option<u64>) {
    let gen = app
        .state::<AppState>()
        .status_gen
        .fetch_add(1, Ordering::SeqCst)
        + 1;
    if let Some(win) = app.get_webview_window("main") {
        position_window(app);
        let _ = win.show();
        let _ = app.emit("status", json!({ "state": state, "message": message }));
        if let Some(ms) = autohide_ms {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                let st = app.state::<AppState>();
                let idle = *st.phase.lock().unwrap() == Phase::Idle;
                if idle && st.status_gen.load(Ordering::SeqCst) == gen {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.hide();
                    }
                }
            });
        }
    }
}

/// カーソルのあるモニタ（取れなければプライマリ）の下部中央に配置。
fn position_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let mon = app
            .cursor_position()
            .ok()
            .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
            .or_else(|| win.primary_monitor().ok().flatten());
        if let Some(mon) = mon {
            let scale = mon.scale_factor();
            let size = mon.size();
            let pos = mon.position();
            let mon_w = size.width as f64 / scale;
            let mon_h = size.height as f64 / scale;
            let x = pos.x as f64 / scale + (mon_w - WIN_W) / 2.0;
            let y = pos.y as f64 / scale + mon_h - WIN_H - 48.0;
            let _ = win.set_position(LogicalPosition::new(x, y));
        }
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{MenuBuilder, MenuItem};
    use tauri::tray::TrayIconBuilder;

    let display = app.state::<AppState>().shortcut_display.clone();
    let toggle = MenuItem::with_id(
        app,
        "toggle",
        format!("録音の開始/停止（{display}）"),
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;
    let menu = MenuBuilder::new(app)
        .item(&toggle)
        .separator()
        .item(&quit)
        .build()?;

    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    TrayIconBuilder::with_id("tray")
        .icon(icon)
        .icon_as_template(true)
        .tooltip(format!("AnyTranscribe: {display} で音声入力"))
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle" => on_hotkey(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn preview(text: &str) -> String {
    let t: String = text.chars().take(38).collect();
    if text.chars().count() > 38 {
        format!("{t}…")
    } else {
        t
    }
}

fn prettify(shortcut: &str) -> String {
    shortcut
        .split('+')
        .map(|part| match part.trim().to_ascii_lowercase().as_str() {
            "cmd" | "command" | "super" | "meta" => "⌘".to_string(),
            "shift" => "⇧".to_string(),
            "alt" | "option" => "⌥".to_string(),
            "ctrl" | "control" => "⌃".to_string(),
            other => {
                let mut c = other.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join("")
}
