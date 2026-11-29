//! Agent catalog detection and the queued CLI installer.
//! Moved out of lib.rs; shared helpers come from the crate root.
use super::*;

#[derive(Serialize)]
pub(crate) struct Integration {
    pub(crate) id: String,
    pub(crate) method: String,
    pub(crate) action: String,
    pub(crate) url: String,
}
#[tauri::command]
pub(crate) fn integrations() -> Vec<Integration> {
    [
        (
            "claude",
            "npm",
            "install",
            "https://code.claude.com/docs/en/setup",
        ),
        (
            "codex",
            "npm",
            "install",
            "https://developers.openai.com/codex/cli",
        ),
        (
            "gemini",
            "npm",
            "install",
            "https://github.com/google-gemini/gemini-cli",
        ),
        ("opencode", "npm", "install", "https://opencode.ai/docs/"),
        ("qwen", "npm", "install", "https://github.com/QwenLM/qwen-code"),
        ("aider", "uv", "install", "https://aider.chat/docs/install.html"),
        (
            "goose",
            "native",
            "guide",
            "https://block.github.io/goose/docs/getting-started/installation/",
        ),
        ("grok", "api", "connect", "https://docs.x.ai/"),
    ]
    .iter()
    .map(|(id, method, action, url)| Integration {
        id: id.to_string(),
        method: method.to_string(),
        action: action.to_string(),
        url: url.to_string(),
    })
    .collect()
}
#[tauri::command]
pub(crate) async fn agents() -> Vec<Agent> {
    #[cfg(windows)]
    let codex = crate::windows_cli::codex().await.ok();
    let mut items: Vec<Agent> = AGENTS
        .iter()
        .filter(|(id, _, _, _)| !cfg!(windows) || *id == "codex")
        .map(|(id, name, bin, pkg)| {
            let detected = if bin.is_empty() { None } else { find_bin(bin) };
            #[cfg(windows)]
            let detected = if *id == "codex" { codex.clone() } else { detected };
            // Check NEXUS-managed installation directly even if the GUI process inherited an old PATH.
            let managed = if bin.is_empty() {
                None
            } else {
                let candidate = app_bin().join(bin);
                if candidate.is_file() {
                    Some(candidate)
                } else {
                    None
                }
            };
            let path = if cfg!(windows) && *id == "codex" { detected } else { detected.or(managed) };
            Agent {
                id: id.to_string(),
                name: name.to_string(),
                installed: path.is_some(),
                path: path.map(|p| p.display().to_string()),
                installable: pkg.is_some() || ["aider", "goose", "antigravity"].contains(id),
            }
        })
        .collect();
    for a in custom_agents::load()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.verified)
    {
        items.push(Agent {
            id: a.id,
            name: a.manifest.name,
            installed: std::path::Path::new(&a.path).is_file(),
            path: Some(a.path),
            installable: false,
        });
    }
    items
}
pub(crate) fn emit(app: &tauri::AppHandle, id: &str, phase: &str, msg: &str, success: Option<bool>) {
    let _ = app.emit(
        "install-event",
        InstallEvent {
            id: id.into(),
            phase: phase.into(),
            message: msg.into(),
            success,
        },
    );
}
pub(crate) async fn update(
    app: &tauri::AppHandle,
    jobs: &Arc<Mutex<HashMap<String, InstallStatus>>>,
    id: &str,
    phase: &str,
    msg: &str,
    success: Option<bool>,
) {
    jobs.lock().await.insert(
        id.into(),
        InstallStatus {
            id: id.into(),
            phase: phase.into(),
            message: msg.into(),
            success,
        },
    );
    emit(app, id, phase, msg, success);
}
#[tauri::command]
pub(crate) async fn install_status(state: tauri::State<'_, State>) -> Result<Vec<InstallStatus>, String> {
    Ok(state.jobs.lock().await.values().cloned().collect())
}
#[tauri::command]
pub(crate) async fn cancel_install(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    let flags = state.cancels.lock().await;
    if let Some(flag) = flags.get(&id) {
        flag.store(true, Ordering::SeqCst);
        Ok(())
    } else {
        Err("No active installation".into())
    }
}
#[tauri::command]
pub(crate) async fn install_agent(
    app: tauri::AppHandle,
    state: tauri::State<'_, State>,
    id: String,
) -> Result<(), String> {
    if !AGENTS
        .iter()
        .any(|a| a.0 == id && (a.3.is_some() || ["aider", "goose", "antigravity"].contains(&a.0)))
    {
        return Err("No supported automatic installer".into());
    }
    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut jobs = state.jobs.lock().await;
        if jobs.get(&id).is_some_and(|j| {
            matches!(
                j.phase.as_str(),
                "queued" | "checking" | "installing" | "verifying"
            )
        }) {
            return Err("Installation already queued or running".into());
        }
        let mut cancels = state.cancels.lock().await;
        cancels.insert(id.clone(), flag.clone());
        jobs.insert(id.clone(), InstallStatus {
            id: id.clone(), phase: "queued".into(), message: "Waiting for installer lock".into(), success: None,
        });
    }
    let jobs = state.jobs.clone();
    let lock = state.install_lock.clone();
    let cancels = state.cancels.clone();
    emit(&app, &id, "queued", "Waiting for installer lock", None);
    tauri::async_runtime::spawn(async move {
        let guard = tokio::select! {
            biased;
            _ = cancelled(&flag) => None,
            guard = lock.lock_owned() => Some(guard),
        };
        let result = if guard.is_some() && !flag.load(Ordering::SeqCst) {
            update(&app, &jobs, &id, "checking", "Installer started", None).await;
            install_agent_inner(&app, &id, flag.clone()).await
        } else {
            Err("Cancelled before starting".into())
        };
        cancels.lock().await.remove(&id);
        drop(guard);
        if let Err(reason) = result {
            let phase = if flag.load(Ordering::SeqCst) {
                "cancelled"
            } else {
                "failed"
            };
            update(&app, &jobs, &id, phase, &reason, Some(false)).await;
        } else {
            update(
                &app,
                &jobs,
                &id,
                "installed",
                "CLI is ready. Connect or reuse a provider account.",
                Some(true),
            )
            .await;
        }
    });
    Ok(())
}

async fn cancelled(flag: &AtomicBool) {
    while !flag.load(Ordering::SeqCst) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
pub(crate) async fn install_agent_inner(
    app: &tauri::AppHandle,
    id: &str,
    cancel: Arc<AtomicBool>,
) -> Result<(), String> {
    if ["goose", "antigravity"].contains(&id) {
        return native_install::install(app, id, cancel).await;
    }
    if id == "aider" {
        emit(app, id, "checking", "Looking for uv package manager", None);
        let uv=find_bin("uv").ok_or("uv is not installed. Install uv from https://docs.astral.sh/uv/getting-started/installation/ then retry")?;
        emit(app, id, "installing", "Running uv tool install aider-chat", None);
        let mut cmd = crate::new_command(uv);
        cmd.args(["tool", "install", "aider-chat"])
            .current_dir(home())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let result = tokio::time::timeout(Duration::from_secs(600), cmd.output())
            .await
            .map_err(|_| "Aider install timed out".to_string())?
            .map_err(|e| e.to_string())?;
        emit(
            app,
            id,
            "installing",
            &String::from_utf8_lossy(&result.stdout),
            None,
        );
        emit(
            app,
            id,
            "installing",
            &String::from_utf8_lossy(&result.stderr),
            None,
        );
        if !result.status.success() {
            return Err(format!("uv exited: {}", result.status));
        }
        emit(app, id, "verifying", "Checking Aider executable", None);
        if find_bin("aider").is_none() && !home().join(".local/bin/aider").exists() {
            return Err("Aider installed but executable not found; check ~/.local/bin".into());
        }
        return Ok(());
    }
    let (bin, pkg) = AGENTS
        .iter()
        .find(|a| a.0 == id)
        .and_then(|a| a.3.map(|p| (a.2, p)))
        .ok_or("No supported automatic installer")?;
    #[cfg(windows)]
    {
        return install_npm_windows(app, id, bin, pkg, &cancel).await;
    }
    #[cfg(not(windows))]
    {
    emit(app, id, "queued", "Waiting for the installation queue", None);
    emit(app, id, "checking", "Checking local Node.js and npm", None);
    let node =
        node_bin().ok_or("Node.js/npm not found. Install Node.js 22+ using nvm, then restart NEXUS.")?;
    let version = crate::new_command(node.join("node"))
        .arg("--version")
        .output()
        .await
        .map_err(|e| e.to_string())?;
    let v = String::from_utf8_lossy(&version.stdout);
    let major = v
        .trim()
        .trim_start_matches('v')
        .split('.')
        .next()
        .unwrap_or("0")
        .parse::<u32>()
        .unwrap_or(0);
    emit(
        app,
        id,
        "checking",
        &format!("Node.js {} detected", v.trim()),
        None,
    );
    if major < 22 {
        return Err(format!("Node.js 22+ required; detected {}", v.trim()));
    }
    let prefix = crate::app_data();
    std::fs::create_dir_all(prefix.join("bin")).map_err(|e| e.to_string())?;
    emit(
        app,
        id,
        "installing",
        &format!("Installing {} using npm", pkg),
        None,
    );
    // Invoke npm's JS entrypoint with the selected Node binary. Avoid macOS GUI PATH/shebang problems.
    let npm_js = node.join("../lib/node_modules/npm/bin/npm-cli.js");
    if !npm_js.is_file() {
        return Err(format!("npm-cli.js not found at {}", npm_js.display()));
    }
    emit(
        app,
        id,
        "checking",
        &format!("Using npm {}", npm_js.display()),
        None,
    );
    let mut cmd = crate::new_command(node.join("node"));
    cmd.arg(&npm_js);
    let path = std::env::join_paths(std::iter::once(node.clone()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>(),
    )).map_err(|error| error.to_string())?;
    cmd.args(["install", "-g", pkg, "--no-audit", "--no-fund"])
        .env("NPM_CONFIG_PREFIX", &prefix)
        .env("PATH", path)
        .current_dir(home());
    run_npm(app, id, cmd, &cancel).await?;
    emit(app, id, "verifying", "Verifying installed CLI executable", None);
    if !prefix.join("bin").join(bin).is_file() {
        return Err("CLI executable not found after npm install".into());
    }
    Ok(())
    }
}

#[cfg(windows)]
async fn install_npm_windows(app: &tauri::AppHandle, id: &str, bin: &str, package: &str, cancel: &AtomicBool) -> Result<(), String> {
    use crate::windows_cli::{self, Npm};
    if bin == "codex" {
        emit(app, id, "checking", "Checking for a compatible existing Codex CLI", None);
        let existing = tokio::select! {
            result = windows_cli::codex() => result,
            _ = cancelled(cancel) => return Err("Installation cancelled".into()),
        };
        match existing {
            Ok(path) => {
                emit(app, id, "verifying", &format!("Reusing {}. App Server and GPT-6.2 Sol High verified.", path.display()), None);
                return Ok(());
            }
            Err(error) => emit(app, id, "checking", &error, None),
        }
    }
    let npm = Npm::discover()?;
    let version = tokio::time::timeout(Duration::from_secs(10),
        crate::new_command(&npm.node).kill_on_drop(true).arg("--version").output())
        .await.map_err(|_| "Node.js version check timed out")?.map_err(|error| format!("Cannot start Node.js: {error}"))?;
    let value = String::from_utf8_lossy(&version.stdout);
    let value = value.trim();
    let major = value.strip_prefix('v').and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u32>().ok());
    if !version.status.success() || !major.is_some_and(|major| major >= 22) {
        return Err(format!("Node.js 22+ is required. {} reported {value:?} ({}).", npm.node.display(), version.status));
    }
    emit(app, id, "checking", &format!("Node.js {value} · {}", npm.node.display()), None);
    emit(app, id, "checking", &format!("npm launcher: {}", npm.launcher.display()), None);
    let actual = tokio::select! {
        result = npm.global_prefix() => result?,
        _ = cancelled(cancel) => return Err("Installation cancelled".into()),
    };
    emit(app, id, "checking", &format!("Configured npm global prefix: {}", actual.display()), None);
    let prefix = windows_cli::npm_install_prefix();
    std::fs::create_dir_all(&prefix).map_err(|error| format!("Cannot create the per-user CLI directory {}: {error}", prefix.display()))?;
    emit(app, id, "installing", &format!("Installing {package} in the per-user npm prefix {}", prefix.display()), None);
    let mut command = npm.command()?;
    command.args(["install", "--global", package, "--no-audit", "--no-fund", "--include=optional"])
        .env("NPM_CONFIG_PREFIX", &prefix);
    run_npm(app, id, command, cancel).await?;
    emit(app, id, "verifying", "Refreshing executable discovery", None);
    if bin == "codex" {
        let executable = tokio::select! {
            result = windows_cli::verify_install(&prefix) => result?,
            _ = cancelled(cancel) => return Err("Installation cancelled".into()),
        };
        emit(app, id, "verifying", &format!("App Server and GPT-6.2 Sol High verified at {}", executable.display()), None);
    } else if !exe_names(bin).iter().any(|name| prefix.join(name).is_file()) {
        return Err(format!("npm finished, but {bin} was not found in {}", prefix.display()));
    }
    Ok(())
}

async fn run_npm(app: &tauri::AppHandle, id: &str, mut cmd: Command, cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::SeqCst) { return Err("Installation cancelled".into()); }
    emit(app, id, "installing", "Starting npm process...", None);
    cmd.kill_on_drop(true).stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd.spawn().map_err(|e| format!("Cannot start npm: {}", e))?;
    #[cfg(windows)]
    let job = match process_group::WindowsJob::attach(&child) {
        Ok(job) => Some(job),
        Err(_) if child.try_wait().is_ok_and(|status| status.is_some()) => None,
        Err(error) => return Err(format!("Cannot supervise the npm process tree: {error}")),
    };
    #[cfg(unix)]
    let job = process_group::Group::new(&child);
    let stdout = child.stdout.take().ok_or("Missing stdout")?;
    let stderr = child.stderr.take().ok_or("Missing stderr")?;
    let a = app.clone();
    let ident = id.to_string();
    let output = tokio::spawn(async move {
        let mut r = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = r.next_line().await {
            emit(&a, &ident, "installing", &line, None);
        }
    });
    let a = app.clone();
    let ident = id.to_string();
    let errors = tokio::spawn(async move {
        let mut r = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = r.next_line().await {
            emit(&a, &ident, "installing", &line, None);
        }
    });
    let status = tokio::select! {
        biased;
        _ = cancelled(cancel) => Err("Installation cancelled".to_string()),
        result = tokio::time::timeout(Duration::from_secs(600), child.wait()) => {
            result.map_err(|_| "Installation timed out after 10 minutes".to_string()).and_then(|value| value.map_err(|error| format!("npm failed while running: {error}")))
        }
    };
    drop(job);
    if status.is_err() {
        let _ = child.start_kill();
        let _ = child.wait().await;
    }
    for mut reader in [output, errors] {
        if tokio::time::timeout(Duration::from_secs(2), &mut reader).await.is_err() { reader.abort(); }
    }
    let status = status?;
    if !status.success() {
        return Err(format!("npm exited with {status}. See the preceding npm output, resolve the reported error and retry."));
    }
    Ok(())
}
