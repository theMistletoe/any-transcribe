use crate::config::Config;

/// WAVバイト列を OpenAI の音声書き起こしAPIに送ってテキストを得る。
pub async fn transcribe(cfg: &Config, wav: Vec<u8>) -> Result<String, String> {
    let part = reqwest::multipart::Part::bytes(wav)
        .file_name("audio.wav")
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;

    let mut form = reqwest::multipart::Form::new()
        .text("model", cfg.model.clone())
        .part("file", part);
    if let Some(lang) = &cfg.language {
        form = form.text("language", lang.clone());
    }
    if let Some(p) = &cfg.prompt {
        form = form.text("prompt", p.clone());
    }

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("{}/audio/transcriptions", cfg.base_url.trim_end_matches('/'));
    let resp = client
        .post(url)
        .bearer_auth(&cfg.api_key)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("APIリクエストに失敗: {e}"))?;

    let status = resp.status();
    let body = resp.text().await.map_err(|e| e.to_string())?;

    if !status.is_success() {
        let mut msg = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["error"]["message"].as_str().map(String::from))
            .unwrap_or(body);
        if msg.chars().count() > 200 {
            msg = msg.chars().take(200).collect::<String>() + "…";
        }
        return Err(format!("OpenAI APIエラー ({status}): {msg}"));
    }

    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("APIレスポンスの解析に失敗: {e}"))?;
    v["text"]
        .as_str()
        .map(|s| s.trim().to_string())
        .ok_or_else(|| "APIレスポンスに text がありません".into())
}
