use serde_json::{json, Value};
use tauri::Emitter;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

fn publish(app: &tauri::AppHandle, chat: &str, text: &str) {
    let _ = app.emit("chat-text", json!({"chatId":chat,"text":text}));
}
async fn write(stdin: &mut tokio::process::ChildStdin, value: Value) -> Result<(), String> {
    stdin
        .write_all(format!("{value}\n").as_bytes())
        .await
        .map_err(|e| e.to_string())
}
async fn next_event<R: tokio::io::AsyncBufRead + Unpin>(
    lines: &mut tokio::io::Lines<R>,
    idle: std::time::Duration,
) -> Result<Option<String>, String> {
    tokio::time::timeout(idle, lines.next_line())
        .await
        .map_err(|_| "Agent idle timeout: no protocol events for 30 minutes".to_string())?
        .map_err(|e| e.to_string())
}
// Only answer text enters the chat; all other protocol events remain diagnostics.
pub async fn run(
    cmd: Command,
    provider: &str,
    prompt: &str,
    workspace: &str,
    app: &tauri::AppHandle,
    chat: &str,
    images: &[String],
    control: &super::chat_runs::Control,
) -> Result<(String, String), String> {
    run_scoped(cmd, provider, prompt, workspace, app, chat, images, control, None).await
}

pub(crate) async fn run_scoped(
    mut cmd: Command,
    provider: &str,
    prompt: &str,
    workspace: &str,
    app: &tauri::AppHandle,
    chat: &str,
    images: &[String],
    control: &super::chat_runs::Control,
    scoped: Option<&super::chatgpt_bridge::WorkerTurn>,
) -> Result<(String, String), String> {
    if control.stopped() {
        return Err(super::chat_runs::STOPPED.into());
    }
    cmd.kill_on_drop(true)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let _job = if provider == "codex" {
        Some(super::process_group::WindowsJob::attach(&child).map_err(|e| format!("Could not contain Codex process: {e}"))?)
    } else { None };
    let _group = super::process_group::Group::new(&child);
    let mut stdin = child.stdin.take().ok_or("Missing agent stdin")?;
    let mut lines = BufReader::new(child.stdout.take().ok_or("Missing agent stdout")?).lines();
    let mut thread = String::new();
    let mut turn = String::new();
    let mut stderr = child.stderr.take().ok_or("Missing agent stderr")?;
    let err_task = tokio::spawn(async move {
        let mut saved = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = stderr.read(&mut buf).await {
            if n == 0 {
                break;
            }
            let keep = n.min(20000usize.saturating_sub(saved.len()));
            saved.extend_from_slice(&buf[..keep]);
        }
        String::from_utf8_lossy(&saved).to_string()
    });
    let operation = async {
        let mut answer = String::new();
        let mut last_item = String::new();
        let mut diagnostics = String::new();
        let mut completed = false;
        if provider == "codex" {
            write(&mut stdin,json!({"id":1,"method":"initialize","params":{"clientInfo":{"name":"nexus","version":"0.25.1"},"capabilities":{"experimentalApi":scoped.is_some()}}})).await?;
        }
        if provider == "claude" {
            write(
                &mut stdin,
                json!({"type":"user","message":{"role":"user","content":prompt}}),
            )
            .await?;
        }
        while let Some(line) = next_event(&mut lines, std::time::Duration::from_secs(1800)).await? {
            let v: Value = serde_json::from_str(&line).map_err(|_| "Invalid agent stream".to_string())?;
            if diagnostics.len() < 20000 {
                diagnostics.push_str(
                    &line
                        .chars()
                        .take(20000 - diagnostics.len().min(20000))
                        .collect::<String>(),
                );
                diagnostics.push('\n');
            }
            control.diagnostics(&diagnostics);
            if provider == "codex" {
                if let Some(error) = v.get("error").filter(|_| !matches!(v["id"].as_u64(), Some(4 | 5))) {
                    return Err(error.to_string());
                }
                match if v.get("method").is_none() {
                    v.get("id").and_then(Value::as_u64)
                } else {
                    None
                } {
                    Some(1) => {
                        write(&mut stdin, json!({"method":"initialized"})).await?;
                        let mut params = json!({"model":control.model(),"cwd":workspace,"sandbox":"read-only","approvalPolicy":"on-request","ephemeral":true,"config":codex_config(control)});
                        let mut method = "thread/start";
                        if let Some(scope) = scoped {
                            if !scope.read_only {
                                params["sandbox"] = json!("workspace-write");
                            }
                            params["config"] = json!({"model_reasoning_effort":control.effort(),"mcp_servers":{}});
                            params["ephemeral"] = json!(false);
                            params["allowProviderModelFallback"] = json!(false);
                            if let Some(previous) = &scope.thread {
                                method = "thread/resume";
                                params["threadId"] = json!(previous);
                                params["excludeTurns"] = json!(true);
                                if let Some(map) = params.as_object_mut() {
                                    map.remove("ephemeral");
                                    map.remove("allowProviderModelFallback");
                                }
                            }
                        }
                        write(&mut stdin,json!({"id":2,"method":method,"params":params})).await?;
                    }
                    Some(2) => {
                        let id = v
                            .pointer("/result/thread/id")
                            .and_then(Value::as_str)
                            .ok_or("Missing agent thread")?;
                        thread = id.to_owned();
                        if let Some(scope) = scoped {
                            let actual_model = v.pointer("/result/model").and_then(Value::as_str);
                            let actual_effort = v.pointer("/result/reasoningEffort").and_then(Value::as_str);
                            if actual_model != control.model().as_str() || actual_effort != Some(control.effort().as_str()) {
                                return Err(format!("Codex reported unexpected model or reasoning effort: {actual_model:?} / {actual_effort:?}"));
                            }
                            let cwd = v.pointer("/result/cwd").and_then(Value::as_str).ok_or("Codex reported no workspace")?;
                            if std::fs::canonicalize(cwd).ok() != std::fs::canonicalize(workspace).ok() {
                                return Err("Codex reported an unexpected workspace".into());
                            }
                            scope.record_thread(id, actual_model.unwrap_or_default(), actual_effort.unwrap_or_default())?;
                            write(&mut stdin,json!({"id":4,"method":"thread/goal/set","params":{
                                "threadId":id,"objective":scope.objective,"status":"paused","origin":"user"
                            }})).await?;
                            continue;
                        }
                        let mut input = vec![json!({"type":"text","text":prompt})];
                        for path in images {
                            input.push(json!({"type":"localImage","path":path}))
                        }
                        write(&mut stdin,json!({"id":3,"method":"turn/start","params":{"threadId":id,"input":input,"model":control.model(),"effort":control.effort()}})).await?;
                    }
                    Some(3) if scoped.is_some() => {
                        turn = v.pointer("/result/turn/id").and_then(Value::as_str)
                            .ok_or("Codex returned no turn ID")?.into();
                        if let Some(scope) = scoped { scope.record_turn(&turn)?; }
                    }
                    Some(4) if scoped.is_some() => {
                        if let Some(scope) = scoped {
                            scope.may_start()?;
                            scope.record_goal(v.pointer("/result/goal/status").and_then(Value::as_str).unwrap_or("unavailable"))?;
                            scope.record_dispatch()?;
                        }
                        write(&mut stdin,json!({"id":3,"method":"turn/start","params":{
                            "threadId":thread,"input":[{"type":"text","text":prompt}],"model":control.model(),"effort":control.effort(),
                            "approvalPolicy":"on-request"
                        }})).await?;
                    }
                    Some(5) if scoped.is_some() => {
                        if let (Some(scope), Some(status)) = (scoped, v.pointer("/result/goal/status").and_then(Value::as_str)) {
                            scope.record_goal(status)?;
                        }
                        completed = true;
                        break;
                    }
                    _ => {}
                }
                match v.get("method").and_then(Value::as_str).unwrap_or("") {
                    "item/agentMessage/delta" => {
                        if scoped.is_some() && (v["params"]["threadId"] != thread || v["params"]["turnId"] != turn) { continue; }
                        if let Some(delta) = v.pointer("/params/delta").and_then(Value::as_str) {
                            // Codex sends its progress notes and the answer as separate messages; each
                            // starts a new paragraph instead of running into one wall of text.
                            let item = v.pointer("/params/itemId").and_then(Value::as_str).unwrap_or("");
                            if item != last_item {
                                if !answer.trim_end().is_empty() && !answer.ends_with("\n\n") {
                                    answer.truncate(answer.trim_end().len());
                                    answer.push_str("\n\n");
                                }
                                last_item = item.to_string();
                            }
                            answer.push_str(delta);
                            control.update(&answer);
                            publish(app, chat, &control.text());
                        }
                    }
                    // Browser calls are confirmed by the Nexus gateway itself; Codex pre-approves that one
                    // server, and its elicitation is accepted so the user is not asked twice.
                    "mcpServer/elicitation/request"
                        if control.browser().is_some()
                            && v.pointer("/params/serverName").and_then(Value::as_str)
                                == Some(super::browser_tools::SERVER) =>
                    {
                        write(
                            &mut stdin,
                            json!({"id":v["id"],"result":{"action":"accept","content":{}}}),
                        )
                        .await?;
                    }
                    // Other MCP servers (Atlassian, GitHub…) ask before a tool call through an elicitation.
                    // It used to be answered “not supported”, which the agent read as the user's refusal;
                    // now it is a permission card like any other action.
                    "mcpServer/elicitation/request" => {
                        let server = v
                            .pointer("/params/serverName")
                            .and_then(Value::as_str)
                            .unwrap_or("mcp")
                            .to_string();
                        let message = v
                            .pointer("/params/message")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let allow = if control.is_specialist() {
                            false
                        } else {
                            super::chat_permissions::ask_with_grants(
                                app,
                                chat,
                                "codex",
                                "tool",
                                json!({"tool_name": format!("mcp__{server}"), "input": {"server": server, "request": message}, "description": message}),
                                scoped.is_none(),
                            )
                            .await?
                        };
                        if allow {
                            control.mark_permission();
                        }
                        let result = if allow {
                            json!({"action":"accept","content":{}})
                        } else {
                            json!({"action":"decline"})
                        };
                        write(&mut stdin, json!({"id":v["id"],"result":result})).await?;
                    }
                    "item/tool/requestUserInput" => {
                        let response = if control.is_specialist() {
                            json!({"answers":{}})
                        } else {
                            super::chat_questions::ask(app, chat, v["params"]["questions"].clone()).await?
                        };
                        write(&mut stdin, json!({"id":v["id"],"result":response})).await?;
                    }
                    "item/commandExecution/requestApproval"
                    | "item/fileChange/requestApproval"
                    | "item/permissions/requestApproval" => {
                        let kind = v["method"].as_str().unwrap();
                        let allow = if control.is_specialist() {
                            false
                        } else {
                            super::chat_permissions::ask_with_grants(app, chat, "codex", kind, v["params"].clone(), scoped.is_none())
                                .await?
                        };
                        if allow {
                            control.mark_permission();
                        }
                        write(&mut stdin,json!({"id":v["id"],"result":super::chat_permissions::codex_response(kind,&v["params"],allow)})).await?;
                    }
                    "turn/completed" => {
                        if scoped.is_some() && (v["params"]["threadId"] != thread || v["params"]["turn"]["id"] != turn) {
                            continue;
                        }
                        if v.pointer("/params/turn/status").and_then(Value::as_str) != Some("completed") {
                            return Err(v.pointer("/params/turn/error").unwrap_or(&v).to_string());
                        }
                        if scoped.is_some() {
                            write(&mut stdin, json!({"id":5,"method":"thread/goal/get","params":{"threadId":thread}})).await?;
                            continue;
                        }
                        completed = true;
                        break;
                    }
                    "model/rerouted" if scoped.is_some() => {
                        return Err("Codex attempted to reroute the required model".into());
                    }
                    "thread/tokenUsage/updated" if scoped.is_some() && v["params"]["threadId"] == thread && v["params"]["turnId"] == turn => {
                        if let (Some(scope), Some(tokens)) = (scoped, v.pointer("/params/tokenUsage/last/totalTokens").and_then(Value::as_u64)) {
                            scope.record_usage(tokens)?;
                        }
                    }
                    "item/started" if scoped.is_some() && v["params"]["threadId"] == thread && v["params"]["turnId"] == turn => {
                        let kind = v.pointer("/params/item/type").and_then(Value::as_str).unwrap_or("item");
                        let _ = app.emit("chat-progress", json!({"chatId":chat,"stage":kind}));
                    }
                    "error" => {
                        if v.pointer("/params/willRetry").and_then(Value::as_bool) != Some(true) {
                            return Err(v["params"].to_string());
                        }
                    }
                    _ => {
                        if v.get("method").is_some() && v.get("id").is_some() {
                            write(&mut stdin,json!({"id":v["id"],"error":{"code":-32601,"message":"Interactive requests are not supported by read-only chat"}})).await?;
                        }
                    }
                }
            } else {
                if v["type"] == "control_request" {
                    let request = &v["request"];
                    if request["subtype"] == "can_use_tool" {
                        let gateway = control.browser().is_some()
                            && request["tool_name"].as_str().is_some_and(|name| {
                                name.starts_with(&format!("mcp__{}__", super::browser_tools::SERVER))
                            });
                        let allow = if control.is_specialist() {
                            false
                        } else if gateway {
                            true
                        } else {
                            super::chat_permissions::ask(app, chat, "claude", "tool", request.clone()).await?
                        };
                        if allow && !gateway {
                            control.mark_permission();
                        }
                        let response = if allow {
                            json!({"behavior":"allow","updatedInput":request["input"]})
                        } else {
                            json!({"behavior":"deny","message":"Пользователь отклонил действие."})
                        };
                        write(&mut stdin,json!({"type":"control_response","response":{"subtype":"success","request_id":v["request_id"],"response":response}})).await?;
                    } else {
                        write(&mut stdin,json!({"type":"control_response","response":{"subtype":"error","request_id":v["request_id"],"error":"Unsupported control request"}})).await?;
                    }
                }
                if v["type"] == "rate_limit_event" {
                    // Subscription windows reported by the official CLI; stored like statusLine readings.
                    if super::record_claude_rate_limit(&control.account(), &v["rate_limit_info"]) {
                        let _ = app.emit("claude-limits", json!({"accountId":control.account()}));
                    }
                }
                // A new text block (Claude writes between tool calls) starts a new paragraph.
                if v["type"] == "stream_event"
                    && v.pointer("/event/type").and_then(Value::as_str) == Some("content_block_start")
                    && v.pointer("/event/content_block/type").and_then(Value::as_str) == Some("text")
                    && !answer.trim_end().is_empty()
                    && !answer.ends_with("\n\n")
                {
                    answer.truncate(answer.trim_end().len());
                    answer.push_str("\n\n");
                }
                if v["type"] == "stream_event"
                    && v.pointer("/event/delta/type").and_then(Value::as_str) == Some("text_delta")
                {
                    if let Some(delta) = v.pointer("/event/delta/text").and_then(Value::as_str) {
                        answer.push_str(delta);
                        control.update(&answer);
                        publish(app, chat, &control.text());
                    }
                }
                if v["type"] == "result" {
                    if v["is_error"] == true {
                        return Err(v.to_string());
                    }
                    // The CLI reports the exact versions it used; aliases are matched to benchmarks by these IDs.
                    if let Some(usage) = v["modelUsage"].as_object().filter(|u| !u.is_empty()) {
                        let ids: Vec<&str> = usage.keys().map(String::as_str).collect();
                        diagnostics
                            .push_str(&format!("Фактические модели Claude Code: {}\n", ids.join(", ")));
                        control.diagnostics(&diagnostics);
                    }
                    if let Some(text) = v["result"].as_str() {
                        answer = text.to_string();
                        control.update(&answer);
                        publish(app, chat, &control.text());
                    }
                    completed = true;
                    break;
                }
            }
            if answer.len() > 190000 {
                return Err("Agent answer exceeded the chat limit".into());
            }
        }
        if !completed {
            return Err("Agent stream ended before completion".into());
        }
        if answer.trim().is_empty() {
            return Err("Agent returned no answer".into());
        }
        Ok((answer, diagnostics))
    };
    let result = tokio::select! {biased;_=control.cancelled()=>Err(super::chat_runs::STOPPED.into()),value=operation=>value};
    if scoped.is_some() && control.stopped() && !turn.is_empty() {
        let interrupt = async {
            write(&mut stdin, json!({"id":99,"method":"turn/interrupt","params":{"threadId":thread,"turnId":turn}})).await?;
            while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
                let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
                if v["method"] == "turn/completed" && v["params"]["threadId"] == thread
                    && v["params"]["turn"]["id"] == turn && v["params"]["turn"]["status"] == "interrupted" {
                    return Ok::<_, String>(());
                }
            }
            Err("Codex closed before confirming interruption".into())
        };
        let acknowledged = matches!(tokio::time::timeout(std::time::Duration::from_secs(5), interrupt).await, Ok(Ok(())));
        if let Some(scope) = scoped {
            let _ = scope.record_interruption(acknowledged);
        }
    }
    if scoped.is_some() {
        // Give the official server a chance to release its persistent thread writer before exit.
        if !thread.is_empty() {
            let unsubscribe = async {
                write(&mut stdin, json!({"id":100,"method":"thread/unsubscribe","params":{"threadId":thread}})).await?;
                while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
                    let packet: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
                    if packet["id"] == 100 { break; }
                }
                Ok::<_, String>(())
            };
            let _ = tokio::time::timeout(std::time::Duration::from_secs(3), unsubscribe).await;
        }
        drop(stdin);
        let graceful = tokio::time::timeout(std::time::Duration::from_secs(6), child.wait()).await;
        if !matches!(graceful, Ok(Ok(_))) {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
    } else {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
    let mut err_task = err_task;
    let stderr = match tokio::time::timeout(std::time::Duration::from_secs(2), &mut err_task).await {
        Ok(value) => value.unwrap_or_default(),
        Err(_) => {
            err_task.abort();
            String::new()
        }
    };
    if result.as_ref().err().map(String::as_str) == Some(super::chat_runs::STOPPED) {
        return Err(super::chat_runs::STOPPED.into());
    }
    if provider == "codex" && scoped.is_none() && windows_runtime_unavailable(&stderr) {
        return Err("NEXUS_CODEX_WINDOWS_RUNTIME_UNAVAILABLE".into());
    }
    result
        .map(|(text, log)| (text, format!("{log}\n{stderr}")))
        .map_err(|e| format!("{e}\n{stderr}"))
}

fn windows_runtime_unavailable(stderr: &str) -> bool {
    stderr.lines().any(|line| {
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        entry["level"] == "ERROR"
            && entry["target"] == "codex_core::tools::router"
            && entry["fields"]["error"].as_str().is_some_and(|error| {
                error.contains("app runtime provisioning service is unavailable; refusing helper fallback")
            })
    })
}

#[cfg(test)]
#[test]
fn detects_provider_runtime_failure_from_structured_stderr() {
    let diagnostic = json!({
        "level": "ERROR",
        "target": "codex_core::tools::router",
        "fields": {"error": "exec_command failed: app runtime provisioning service is unavailable; refusing helper fallback"}
    });
    assert!(windows_runtime_unavailable(&diagnostic.to_string()));
    assert!(!windows_runtime_unavailable(diagnostic["fields"]["error"].as_str().unwrap()));
    let unrelated = json!({"level":"ERROR", "target":"codex_core::tools::router","fields":{"error":"Other failure"}});
    assert!(!windows_runtime_unavailable(&unrelated.to_string()));
}

/// Codex thread config: reasoning effort, plus the Nexus browser gateway when this chat has one.
fn codex_config(control: &super::chat_runs::Control) -> Value {
    let mut config = json!({"model_reasoning_effort":control.effort()});
    if let Some(browser) = control.browser() {
        config[format!("mcp_servers.{}", super::browser_tools::SERVER)] = browser.codex_config();
    }
    if !control.is_specialist() {
        for (key, value) in super::mcp_servers::codex_entries() {
            config[key] = value;
        }
    }
    config
}
#[cfg(test)]
mod idle_tests {
    use super::*;
    #[tokio::test]
    async fn activity_resets_wait_and_silent_stream_expires() {
        let (mut writer, reader) = tokio::io::duplex(256);
        let mut lines = BufReader::new(reader).lines();
        let send = tokio::spawn(async move {
            for _ in 0..4 {
                tokio::time::sleep(std::time::Duration::from_millis(40)).await;
                writer.write_all(b"event\n").await.unwrap();
            }
            writer
        });
        for _ in 0..4 {
            assert_eq!(
                next_event(&mut lines, std::time::Duration::from_millis(120))
                    .await
                    .unwrap()
                    .as_deref(),
                Some("event")
            );
        }
        let _writer = send.await.unwrap();
        assert!(next_event(&mut lines, std::time::Duration::from_millis(10))
            .await
            .unwrap_err()
            .contains("idle timeout"));
    }
}
