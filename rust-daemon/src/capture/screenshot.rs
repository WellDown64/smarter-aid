use ashpd::desktop::screenshot::Screenshot;
use anyhow::Context;
use base64::Engine;

pub async fn capture() -> anyhow::Result<String> {
    let response = Screenshot::request()
        .interactive(false)
        .modal(false)
        .send()
        .await
        .context("Screenshot portal request failed")?
        .response()
        .context("Screenshot portal response failed")?;

    let uri = response.uri().as_str();
    let path = uri.strip_prefix("file://").unwrap_or(uri);
    let data = tokio::fs::read(path)
        .await
        .context("Failed to read screenshot file")?;

    Ok(base64::engine::general_purpose::STANDARD.encode(&data))
}
