use std::path::PathBuf;

#[derive(Clone)]
pub struct Config {
    pub api_key: String,
    pub model: String,
    pub language: Option<String>,
    pub prompt: Option<String>,
    pub base_url: String,
}

/// `.env` を複数の場所から読み込む。既に設定済みの環境変数が最優先。
/// 優先順: 実環境変数 > カレント(親を遡る) .env > 実行ファイル隣の .env
/// > ~/.config/anytranscribe/.env > ~/.anytranscribe.env
fn load_env_files() {
    let _ = dotenvy::dotenv();

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(".env"));
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        candidates.push(home.join(".config/anytranscribe/.env"));
        candidates.push(home.join(".anytranscribe.env"));
    }
    for p in candidates {
        if p.is_file() {
            let _ = dotenvy::from_path(&p);
        }
    }
}

fn env_nonempty(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

pub fn load() -> Result<Config, String> {
    load_env_files();

    let api_key = env_nonempty("OPENAI_API_KEY")
        .or_else(|| env_nonempty("OPEN_AI_API_KEY"))
        .ok_or_else(|| {
            "APIキーが見つかりません。.env に OPENAI_API_KEY を設定してください（インストール版は ~/.config/anytranscribe/.env）".to_string()
        })?;

    Ok(Config {
        api_key,
        model: env_nonempty("OPENAI_TRANSCRIBE_MODEL").unwrap_or_else(|| "gpt-4o-transcribe".into()),
        language: env_nonempty("OPENAI_TRANSCRIBE_LANGUAGE"),
        prompt: env_nonempty("OPENAI_TRANSCRIBE_PROMPT"),
        base_url: env_nonempty("OPENAI_BASE_URL").unwrap_or_else(|| "https://api.openai.com/v1".into()),
    })
}

pub fn shortcut_string() -> String {
    env_nonempty("ANY_TRANSCRIBE_SHORTCUT").unwrap_or_else(|| "Shift+Cmd+Space".into())
}
