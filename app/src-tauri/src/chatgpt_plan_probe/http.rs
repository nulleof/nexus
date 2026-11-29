use serde_json::Value;
use std::process::Stdio;
use tauri::Url;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Child,
};

const TRAILER: &str = "NEXUS_CHATGPT_PLAN_HTTP:";
const LIMIT: usize = 1_048_576;

pub(super) fn form(fields: &[(&str, &str)]) -> String {
    let mut url = Url::parse("https://auth.openai.com/").expect("fixed URL");
    url.query_pairs_mut().extend_pairs(fields.iter().copied());
    url.query().unwrap_or_default().to_owned()
}

fn config_value(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\r', "\\r")
            .replace('\n', "\\n")
    )
}

async fn start(url: &str, token: Option<&str>, body: Option<(&str, &str)>) -> Result<Child, String> {
    let mut config = format!("url = {}\n", config_value(url));
    if let Some(token) = token {
        if !token.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err("CHATGPT_PLAN_TOKEN_INVALID".into());
        }
        config.push_str(&format!(
            "header = {}\n",
            config_value(&format!("Authorization: Bearer {token}"))
        ));
    }
    if let Some((content_type, data)) = body {
        config.push_str(&format!(
            "header = {}\ndata-raw = {}\n",
            config_value(&format!("Content-Type: {content_type}")),
            config_value(data)
        ));
    }
    let system = std::env::var_os("SystemRoot").ok_or("CHATGPT_PLAN_NETWORK")?;
    let mut child = crate::new_command(std::path::PathBuf::from(system).join("System32/curl.exe"))
        .args([
            "--disable",
            "--silent",
            "--no-buffer",
            "--proto",
            "=https",
            "--connect-timeout",
            "10",
            "--max-time",
            "90",
            "--max-filesize",
            "1048576",
            "--write-out",
            &format!("\n{TRAILER}%{{response_code}}\n"),
            "--config",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "CHATGPT_PLAN_NETWORK")?;
    child
        .stdin
        .take()
        .ok_or("CHATGPT_PLAN_NETWORK")?
        .write_all(config.as_bytes())
        .await
        .map_err(|_| "CHATGPT_PLAN_NETWORK")?;
    Ok(child)
}

fn provider_error(status: u16, body: &str) -> String {
    let code = serde_json::from_str::<Value>(body).ok().and_then(|v| {
        v["error"]
            .as_str()
            .or_else(|| v["error"]["code"].as_str())
            .map(str::to_owned)
    });
    match (status, code.as_deref()) {
        (_, Some("subscription_sharing_user_not_eligible")) => "CHATGPT_PLAN_NOT_ELIGIBLE",
        (_, Some("subscription_sharing_usage_limit_exceeded")) | (429, _) => "CHATGPT_PLAN_USAGE_LIMIT",
        (_, Some("invalid_grant")) | (401, _) => "CHATGPT_PLAN_REAUTHORIZE",
        (403, _) => "CHATGPT_PLAN_PERMISSION_UNAVAILABLE",
        (503, _) => "CHATGPT_PLAN_SERVICE_UNAVAILABLE",
        (400 | 404, Some("model_not_found" | "model_not_available" | "unsupported_model")) => {
            "CHATGPT_PLAN_MODEL_UNAVAILABLE"
        }
        _ => return format!("CHATGPT_PLAN_HTTP_{status}"),
    }
    .into()
}

async fn read(
    url: &str,
    token: Option<&str>,
    body: Option<(&str, &str)>,
    mut on_line: impl FnMut(&str) -> Result<(), String>,
) -> Result<String, String> {
    let mut child = start(url, token, body).await?;
    let mut lines = BufReader::new(child.stdout.take().ok_or("CHATGPT_PLAN_NETWORK")?).lines();
    let mut status = None;
    let mut response = String::new();
    while let Some(line) = lines.next_line().await.map_err(|_| "CHATGPT_PLAN_NETWORK")? {
        if let Some(code) = line.strip_prefix(TRAILER) {
            status = code.parse::<u16>().ok();
            continue;
        }
        if response.len() + line.len() >= LIMIT {
            return Err("CHATGPT_PLAN_RESPONSE_TOO_LARGE".into());
        }
        response.push_str(&line);
        response.push('\n');
        on_line(&line)?;
    }
    let status = status
        .filter(|status| *status != 0)
        .ok_or("CHATGPT_PLAN_NETWORK")?;
    if !child.wait().await.map_err(|_| "CHATGPT_PLAN_NETWORK")?.success() {
        return Err("CHATGPT_PLAN_INTERRUPTED".into());
    }
    if !(200..300).contains(&status) {
        return Err(provider_error(status, &response));
    }
    Ok(response)
}

pub(super) async fn request(url: &str, token: Option<&str>, data: Option<&str>) -> Result<String, String> {
    read(
        url,
        token,
        data.map(|data| ("application/x-www-form-urlencoded", data)),
        |_| Ok(()),
    )
    .await
}

#[derive(Default)]
struct Events {
    data: String,
    model: Option<String>,
    text_seen: bool,
    completed: bool,
    error: Option<&'static str>,
}

impl Events {
    fn line(&mut self, line: &str, emit: &mut impl FnMut(&str)) -> Result<(), String> {
        if let Some(data) = line.strip_prefix("data:") {
            if !self.data.is_empty() {
                self.data.push('\n');
            }
            self.data.push_str(data.strip_prefix(' ').unwrap_or(data));
        }
        if !line.is_empty() || self.data.is_empty() {
            return Ok(());
        }
        let data = std::mem::take(&mut self.data);
        if data == "[DONE]" {
            return Ok(());
        }
        let event = serde_json::from_str::<Value>(&data).map_err(|_| "CHATGPT_PLAN_STREAM_INVALID")?;
        match event["type"].as_str() {
            Some("response.output_text.delta") if !self.completed && self.error.is_none() => {
                if let Some(delta) = event["delta"].as_str().filter(|v| !v.is_empty()) {
                    self.text_seen = true;
                    emit(delta);
                }
            }
            Some("response.completed") if event["response"]["status"].as_str() == Some("completed") => {
                self.completed = true;
                self.model = event["response"]["model"].as_str().map(str::to_owned);
            }
            Some("response.failed" | "error") => {
                self.error = Some("CHATGPT_PLAN_RESPONSE_FAILED");
            }
            Some("response.incomplete") => self.error = Some("CHATGPT_PLAN_RESPONSE_INCOMPLETE"),
            _ => {}
        }
        Ok(())
    }

    fn finish(self) -> Result<Option<String>, String> {
        if let Some(error) = self.error {
            return Err(error.into());
        }
        if !self.completed {
            return Err("CHATGPT_PLAN_INTERRUPTED".into());
        }
        if !self.text_seen {
            return Err("CHATGPT_PLAN_EMPTY_RESPONSE".into());
        }
        Ok(self.model)
    }
}

pub(super) async fn infer(
    token: &str,
    model: &str,
    mut emit: impl FnMut(&str),
) -> Result<Option<String>, String> {
    let body = serde_json::json!({
        "model":model, "stream":true, "store":false,
        "input":[{"role":"user", "content":"Reply with exactly: Hello, Nexus!"}]
    })
    .to_string();
    let mut events = Events::default();
    read(
        "https://api.openai.com/v1/responses",
        Some(token),
        Some(("application/json", &body)),
        |line| events.line(line, &mut emit),
    )
    .await?;
    events.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_requires_a_successful_terminal_event() {
        let mut text = String::new();
        let mut events = Events::default();
        events
            .line(
                r#"data: {"type":"response.output_text.delta","delta":"Hello"}"#,
                &mut |_| {},
            )
            .unwrap();
        events.line("", &mut |delta| text.push_str(delta)).unwrap();
        assert_eq!(text, "Hello");
        assert_eq!(events.finish().unwrap_err(), "CHATGPT_PLAN_INTERRUPTED");
        let mut events = Events {
            text_seen: true,
            ..Events::default()
        };
        events
            .line(
                r#"data: {"type":"response.completed","response":{"status":"completed","model":"fixture"}}"#,
                &mut |_| {},
            )
            .unwrap();
        events.line("", &mut |_| {}).unwrap();
        assert_eq!(events.finish().unwrap().as_deref(), Some("fixture"));
        let mut events = Events {
            text_seen: true,
            ..Events::default()
        };
        events
            .line(r#"data: {"type":"response.incomplete"}"#, &mut |_| {})
            .unwrap();
        events.line("", &mut |_| {}).unwrap();
        assert_eq!(events.finish().unwrap_err(), "CHATGPT_PLAN_RESPONSE_INCOMPLETE");
    }
}
