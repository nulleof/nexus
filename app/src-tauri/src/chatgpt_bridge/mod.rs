mod commands;
mod continuation;
mod files;
mod protocol;
pub(crate) mod provider;
mod scope;
mod state;
#[cfg(test)]
mod tests;
pub(crate) mod worker;

use crate::{chat_runs, Emitter};
use protocol::valid_id;
use serde::{Deserialize, Serialize};
use serde_json::json;
use state::*;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use tauri::AppHandle;

pub(crate) use worker::WorkerTurn;
pub(crate) use provider::{ensure_worker_route, ProductDirector};
static STORE: Mutex<()> = Mutex::new(());
static LIVE: LazyLock<Mutex<HashMap<String, PathBuf>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static PREPARED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn storage_dir() -> PathBuf {
    crate::app_data().join("orchestration")
}

fn is_live(id: &str) -> bool {
    LIVE.lock().is_ok_and(|running| running.contains_key(id))
}

fn prepared_here(id: &str) -> bool {
    PREPARED.lock().is_ok_and(|prepared| prepared.contains(id))
}

fn state_path(id: &str) -> PathBuf {
    storage_dir().join(id).join("state.json")
}

fn load(id: &str) -> Result<Bridge, String> {
    match fs::read(state_path(id)) {
        Ok(data) => {
            let state: Bridge = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
            if state.project_id != id {
                return Err("Project state identity mismatch".into());
            }
            Ok(state)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Bridge::new(id.to_owned())),
        Err(e) => Err(e.to_string()),
    }
}

fn save(state: &Bridge) -> Result<(), String> {
    let path = state_path(&state.project_id);
    let dir = path.parent().ok_or("Invalid state path")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{}.tmp", crate::project_id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(state).map_err(|e| e.to_string())?;
    let result = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = result.and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(error.to_string());
    }
    Ok(())
}

fn project(id: &str) -> Result<crate::NexusProject, String> {
    if !valid_id(id) {
        return Err("Invalid project ID".into());
    }
    crate::load_project_store()?
        .projects
        .into_iter()
        .find(|p| p.id == id && !p.system)
        .ok_or("Select a local project in the Nexus sidebar".into())
}

fn transaction<T>(id: &str, operation: impl FnOnce(&mut Bridge) -> Result<T, String>) -> Result<T, String> {
    if !valid_id(id) {
        return Err("Invalid project ID".into());
    }
    let _guard = STORE.lock().map_err(|_| "Project store unavailable")?;
    fs::create_dir_all(storage_dir()).map_err(|e| e.to_string())?;
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(storage_dir().join("state.lock"))
        .map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    let mut state = load(id)?;
    let result = operation(&mut state)?;
    save(&state)?;
    Ok(result)
}

#[cfg(windows)]
pub fn lock_application() -> Result<File, std::io::Error> {
    fs::create_dir_all(storage_dir())?;
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(storage_dir().join("application.lock"))?;
    lock.try_lock().map_err(std::io::Error::from)?;
    Ok(lock)
}

fn notify(app: &AppHandle, id: &str) {
    let _ = app.emit("chatgpt-bridge-updated", json!({"projectId":id}));
}

#[cfg(windows)]
pub fn resume_queued(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Ok(db) = crate::load_project_store() {
            for project in db.projects.into_iter().filter(|project| !project.system) {
                if state_path(&project.id).exists() {
                    worker::schedule(&app, &project.id);
                }
            }
        }
    });
}

#[tauri::command]
pub fn orc_state(project_id: String) -> Result<Bridge, String> {
    project(&project_id)?;
    let _guard = STORE.lock().map_err(|_| "Project store unavailable")?;
    let mut state = load(&project_id)?;
    if state.recover() {
        save(&state)?;
    }
    Ok(state)
}

#[tauri::command]
pub fn orc_pending(project_id: String) -> Result<serde_json::Value, String> {
    let ids: Vec<_> = orc_state(project_id)?
        .workers
        .into_iter()
        .map(|worker| worker.id)
        .collect();
    Ok(json!({
        "permissions":crate::chat_permissions::pending_for(&ids),
        "questions":crate::chat_questions::pending_for(&ids),
    }))
}

#[derive(Deserialize)]
pub struct Settings {
    #[serde(default)]
    conversation: String,
    extra_high_attested: bool,
    account_id: String,
    reasoning_mode: Option<String>,
    routing_mode: Option<continuation::RoutingMode>,
    run_minutes: u64,
    max_workers: usize,
    max_iterations: usize,
}

#[tauri::command]
pub fn orc_bind(project_id: String, settings: Settings) -> Result<Bridge, String> {
    let project = project(&project_id)?;
    validate_workspace(Path::new(&project.workspace))?;
    account_config(&settings.account_id)?;
    if let Some(mode) = &settings.reasoning_mode {
        crate::chat_continuation::effort(mode, 2)?;
    }
    if !(1..=8).contains(&settings.max_workers)
        || !(1..=20).contains(&settings.max_iterations)
        || !(1..=1440).contains(&settings.run_minutes)
    {
        return Err("Execution limits are out of range".into());
    }
    transaction(&project_id, |state| {
        let url = if settings.conversation.trim().is_empty() {
            state.conversation.clone()
        } else {
            Some(conversation(&settings.conversation)?)
        };
        if state.native_project.is_some() && state.conversation != url {
            return Err(
                "The primary discussion conversation belongs to a permanent ChatGPT project binding".into(),
            );
        }
        if state
            .goals
            .last()
            .is_some_and(|goal| !goal.state.terminal() && goal.approved_at.is_some())
            && (state.conversation != url
                || state.account_id != settings.account_id
                || state.max_workers != settings.max_workers
                || state.max_iterations != settings.max_iterations
                || state.run_minutes != settings.run_minutes)
        {
            return Err("Finish or cancel the approved goal before changing its binding or limits".into());
        }
        if state.conversation.is_some() && state.conversation != url
            && (!state.goals.is_empty()
                || state
                    .deliveries
                    .iter()
                    .any(|item| item.state != DeliveryState::Acknowledged))
        {
            return Err("Create another local project to bind a different conversation".into());
        }
        if state.account_id != settings.account_id
            && state.workers.iter().any(|worker| worker.thread.is_some())
        {
            return Err("Existing worker threads are tied to their original Codex account".into());
        }
        state.conversation = url;
        state.extra_high_attested = settings.extra_high_attested;
        state.account_id = settings.account_id;
        if settings.reasoning_mode.is_some() {
            state.reasoning_mode = settings.reasoning_mode;
        }
        if let Some(mode) = settings.routing_mode {
            state.routing_mode = mode;
        }
        state.run_minutes = settings.run_minutes;
        state.max_workers = settings.max_workers;
        state.max_iterations = settings.max_iterations;
        Ok(state.clone())
    })
}

#[tauri::command]
pub fn orc_bind_project(
    project_id: String,
    project_url: String,
    primary_url: Option<String>,
    confirmed: bool,
) -> Result<Bridge, String> {
    let project = project(&project_id)?;
    validate_workspace(Path::new(&project.workspace))?;
    transaction(&project_id, |state| {
        continuation::bind(state, &project_url, primary_url.as_deref().unwrap_or(""), confirmed, unix_seconds())?;
        Ok(state.clone())
    })
}

#[tauri::command]
pub fn orc_continuation_capabilities(project_id: String) -> Result<continuation::Capabilities, String> {
    Ok(orc_state(project_id)?.continuation_capabilities())
}

#[tauri::command]
pub async fn orc_open_project(project_id: String) -> Result<(), String> {
    let state = orc_state(project_id)?;
    let project = state.native_project.ok_or("ChatGPT project is not bound")?;
    let (_, url) = continuation::project_link(&project.url)?;
    crate::open_external(url).await
}

#[tauri::command]
pub fn orc_confirm_continuation(
    project_id: String,
    continuation_id: String,
    conversation_url: String,
    confirmed: bool,
    extra_high: bool,
) -> Result<Bridge, String> {
    project(&project_id)?;
    transaction(&project_id, |state| {
        continuation::confirm(state, &continuation_id, &conversation_url, confirmed, extra_high)?;
        Ok(state.clone())
    })
}

#[tauri::command]
pub fn orc_import_project_review(
    app: AppHandle,
    project_id: String,
    conversation_url: String,
    confirmed: bool,
    extra_high: bool,
    evidence_sent: Option<bool>,
    input: String,
) -> Result<Bridge, String> {
    let project = project(&project_id)?;
    let root = validate_workspace(Path::new(&project.workspace))?;
    let report = continuation::parse_report(&input)?;
    let state = transaction(&project_id, |state| {
        continuation::import(
            state,
            &root,
            &conversation_url,
            confirmed,
            extra_high,
            evidence_sent.unwrap_or(false),
            report,
        )?;
        Ok(state.clone())
    })?;
    worker::schedule(&app, &project_id);
    Ok(state)
}

pub fn account_config(id: &str) -> Result<String, String> {
    if id == "default" {
        return Ok(crate::default_codex_home().to_string_lossy().into_owned());
    }
    crate::load_profiles()?
        .into_iter()
        .find(|row| row.id == id && row.provider == "codex")
        .map(|row| row.config_dir)
        .ok_or_else(|| "Codex account profile was not found".into())
}

#[tauri::command]
pub async fn orc_account(project_id: String) -> Result<String, String> {
    let state = orc_state(project_id)?;
    let config = account_config(&state.account_id)?;
    let mode = state.reasoning_mode.as_deref().unwrap_or("auto");
    let effort = crate::chat_continuation::effort(mode, 2)?;
    let (model, effort) = crate::chat_models::worker_codex(&config, "auto", "balanced", effort, mode == "auto").await?;
    Ok(format!("{model} · {effort}"))
}

#[tauri::command]
pub fn orc_worker(
    project_id: String,
    chat_id: String,
    native_thread: Option<String>,
) -> Result<Bridge, String> {
    let project = project(&project_id)?;
    let chat = crate::load_project_store()?
        .chats
        .into_iter()
        .find(|chat| {
            chat.project_id == project_id && chat.id == chat_id && !chat.archived && chat.deleted_at.is_none()
        })
        .ok_or("Choose an active worker chat from this project")?;
    let workspace = validate_workspace(Path::new(&crate::chat_worktree::chat_workspace(&chat, &project)?))?;
    let thread = native_thread.filter(|id| !id.trim().is_empty());
    if thread.as_ref().is_some_and(|thread| !valid_id(thread)) {
        return Err("Invalid Codex thread ID".into());
    }
    transaction(&project_id, |state| {
        if state.workers.len() >= 8
            || state
                .workers
                .iter()
                .any(|worker| worker.id == chat_id || (thread.is_some() && worker.thread == thread))
        {
            return Err("Worker or thread already exists, or worker capacity was reached".into());
        }
        state.workers.push(Worker {
            id: chat_id,
            name: chat.title,
            workspace,
            thread,
        });
        Ok(state.clone())
    })
}

#[tauri::command]
pub fn orc_receive(
    app: AppHandle,
    project_id: String,
    conversation_url: String,
    input: String,
) -> Result<Bridge, String> {
    let project = project(&project_id)?;
    let root = validate_workspace(Path::new(&project.workspace))?;
    let rows = protocol::parse(&input)?;
    let source = conversation(&conversation_url)?;
    let state = transaction(&project_id, |state| {
        if state.conversation.as_ref() != Some(&source) {
            return Err("Source conversation does not match the project".into());
        }
        state.recover();
        for row in rows {
            if state.native_project.is_some()
                && matches!(
                    row.command,
                    protocol::Command::SubmitReview(_)
                        | protocol::Command::AcceptGoal(_)
                        | protocol::Command::RequestRework(_)
                )
            {
                return Err("Import reviews and corrections through the current project continuation".into());
            }
            commands::apply(state, &root, row)?;
        }
        Ok(state.clone())
    })?;
    worker::schedule(&app, &project_id);
    Ok(state)
}

#[tauri::command]
pub fn orc_control(
    app: AppHandle,
    project_id: String,
    goal_id: String,
    action: String,
) -> Result<Bridge, String> {
    project(&project_id)?;
    let mut stop = Vec::new();
    let state = transaction(&project_id, |state| {
        state.recover();
        let goal = state.active_mut()?;
        if goal.id != goal_id || goal.state.terminal() {
            return Err("Goal is stale or already finished".into());
        }
        match action.as_str() {
            "approve" if goal.state == GoalState::Discussion => {
                goal.contract.approved_write_paths()?;
                goal.approved_at = Some(unix_seconds());
                goal.state = GoalState::Approved;
            }
            "pause" if goal.state.can_queue() => goal.state = GoalState::Paused,
            "resume" if goal.state == GoalState::Paused => goal.state = GoalState::Queued,
            "stop" | "cancel" => {
                if action == "stop" && goal.approved_at.is_none() {
                    return Err("Goal has not been approved".into());
                }
                goal.state = if action == "stop" {
                    GoalState::Paused
                } else {
                    GoalState::Cancelled
                };
                stop.extend(
                    goal.tasks
                        .iter()
                        .filter(|task| task.state == TaskState::Running)
                        .map(|task| task.spec.worker_id.clone()),
                );
            }
            _ => return Err("This action is unavailable in the current goal state".into()),
        }
        state.event(&crate::project_id(), "Owner action", &action, Some(goal_id), None);
        Ok(state.clone())
    })?;
    for chat in stop {
        chat_runs::stop_chat(&chat);
    }
    if action == "resume" {
        worker::schedule(&app, &project_id);
    }
    Ok(state)
}

#[tauri::command]
pub fn orc_interrupt(project_id: String, worker_id: String) -> Result<(), String> {
    let state = orc_state(project_id)?;
    if !state
        .active()?
        .tasks
        .iter()
        .any(|task| task.spec.worker_id == worker_id && task.state == TaskState::Running)
    {
        return Err("This worker has no active Product Goal turn".into());
    }
    if chat_runs::stop_chat(&worker_id) {
        Ok(())
    } else {
        Err("Worker has no local live turn to interrupt".into())
    }
}

#[tauri::command]
pub fn orc_retry_task(app: AppHandle, project_id: String, task_id: String) -> Result<Bridge, String> {
    project(&project_id)?;
    let state = transaction(&project_id, |state| {
        let goal = state.active_mut()?;
        if !matches!(goal.state, GoalState::Blocked | GoalState::Paused)
            || goal
                .tasks
                .iter()
                .any(|task| task.state == TaskState::RecoveryRequired)
        {
            return Err("Resolve uncertain turns before retrying work".into());
        }
        let task = goal
            .tasks
            .iter_mut()
            .find(|task| {
                task.id == task_id
                    && matches!(task.state, TaskState::Interrupted | TaskState::Error)
                    && task.attempts < 3
            })
            .ok_or("Task does not have a safe retry remaining")?;
        if let (Some(model), Some(effort)) = (task.model.take(), task.effort.take()) {
            if task.attempt_settings.is_empty() {
                task.attempt_settings.push(AttemptSettings { attempt: task.attempts, model, effort });
            }
        }
        task.state = TaskState::Queued;
        task.turn_id = None;
        task.turn_requested = false;
        task.error = None;
        task.provider_goal_status = None;
        task.tokens = None;
        goal.state = GoalState::Queued;
        let goal = goal.id.clone();
        state.event(
            &crate::project_id(),
            "Owner action",
            "Retry task",
            Some(goal),
            Some(task_id),
        );
        Ok(state.clone())
    })?;
    worker::schedule(&app, &project_id);
    Ok(state)
}

#[tauri::command]
pub async fn orc_open_chat(project_id: String, delivery_id: Option<String>) -> Result<(), String> {
    let state = orc_state(project_id)?;
    if let Some(record) = delivery_id
        .as_ref()
        .and_then(|id| state.deliveries.iter().find(|item| item.id == *id))
        .and_then(|item| item.continuation_id.as_ref())
        .and_then(|id| state.conversations.iter().find(|record| record.id == *id))
    {
        if let Some(url) = &record.native_url {
            return crate::open_external(conversation(url)?).await;
        }
        let project = state.native_project.ok_or("ChatGPT project is not bound")?;
        return crate::open_external(continuation::project_link(&project.url)?.1).await;
    }
    let target = match delivery_id {
        Some(id) => state
            .deliveries
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.conversation.clone()),
        None => state.conversation,
    }
    .ok_or("Chat binding was not found")?;
    crate::open_external(conversation(&target)?).await
}

#[tauri::command]
pub async fn orc_import_file(project_id: String) -> Result<Bridge, String> {
    project(&project_id)?;
    let selected =
        crate::path_picker::pick_path("file".into(), Some("Select the generated ChatGPT file".into()))
            .await?;
    let Some(path) = selected else {
        return orc_state(project_id);
    };
    transaction(&project_id, |state| {
        if state.conversation.is_none() {
            return Err("Bind a native Chat conversation first".into());
        }
        let goal = state
            .goals
            .last()
            .filter(|goal| !goal.state.terminal())
            .map(|goal| goal.id.clone());
        let id = files::stage_file(
            state,
            Path::new(&path),
            goal.as_deref(),
            None,
            "orchestrator",
            "worker",
        )?;
        state.event(&crate::project_id(), "Artifact imported", &id, goal, None);
        Ok(state.clone())
    })
}

#[derive(Serialize)]
pub struct Prepared {
    text: String,
    paths: Vec<String>,
}

#[tauri::command]
pub fn orc_open_review_files(project_id: String, delivery_id: String) -> Result<(), String> {
    let state = orc_state(project_id)?;
    let item = state
        .deliveries
        .iter()
        .find(|item| item.id == delivery_id && item.continuation_id.is_some())
        .ok_or("Review delivery was not found")?;
    let (dir, _) = files::review_files(&state.project_id, item, &state.artifacts)?;
    #[cfg(windows)]
    return crate::windows_desktop::open(dir.as_os_str());
    #[cfg(not(windows))]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[tauri::command]
pub fn orc_prepare(project_id: String, delivery_id: String, retry: bool) -> Result<Prepared, String> {
    project(&project_id)?;
    let prepared = transaction(&project_id, |state| {
        state.recover();
        let item = state
            .deliveries
            .iter_mut()
            .find(|item| item.id == delivery_id)
            .ok_or("Delivery does not belong to this project")?;
        if item.state == DeliveryState::Acknowledged || (item.state == DeliveryState::Uncertain && !retry) {
            return Err("Check the native conversation before retrying an uncertain delivery".into());
        }
        let paths = if item.continuation_id.is_some() {
            files::review_files(&project_id, item, &state.artifacts)?.1
        } else {
            item.artifacts
                .iter()
                .map(|id| {
                    let artifact = state
                        .artifacts
                        .iter()
                        .find(|artifact| artifact.id == *id)
                        .ok_or("Staged attachment is missing")?;
                    Ok::<_, String>(files::checked_path(artifact)?.to_string_lossy().into_owned())
                })
                .collect::<Result<_, _>>()?
        };
        PREPARED
            .lock()
            .map_err(|_| "Delivery state lock failed")?
            .insert(delivery_id.clone());
        item.state = DeliveryState::Prepared;
        Ok(Prepared {
            text: item.text.clone(),
            paths,
        })
    })?;
    Ok(prepared)
}

#[tauri::command]
pub fn orc_ack(project_id: String, delivery_id: String) -> Result<Bridge, String> {
    project(&project_id)?;
    transaction(&project_id, |state| {
        let item = state
            .deliveries
            .iter_mut()
            .find(|item| item.id == delivery_id)
            .ok_or("Delivery does not belong to this project")?;
        if !matches!(
            item.state,
            DeliveryState::Prepared | DeliveryState::Uncertain | DeliveryState::Acknowledged
        ) {
            return Err("Prepare the delivery before confirming receipt".into());
        }
        item.state = DeliveryState::Acknowledged;
        if let Ok(mut prepared) = PREPARED.lock() {
            prepared.remove(&delivery_id);
        }
        state.event(
            &crate::project_id(),
            "Delivery acknowledged by owner",
            &delivery_id,
            None,
            None,
        );
        Ok(state.clone())
    })
}

#[tauri::command]
pub fn orc_reveal(project_id: String, artifact_id: String) -> Result<(), String> {
    let state = orc_state(project_id)?;
    let artifact = state
        .artifacts
        .iter()
        .find(|item| item.id == artifact_id)
        .ok_or("Artifact was not found")?;
    let path = files::checked_path(artifact)?;
    let dir = path.parent().ok_or("Artifact directory is missing")?;
    #[cfg(windows)]
    return crate::windows_desktop::open(dir.as_os_str());
    #[cfg(not(windows))]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
