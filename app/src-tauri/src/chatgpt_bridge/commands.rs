use super::files;
use super::protocol::{bounded, valid_id, Command, Envelope};
use super::state::*;
use std::path::{Path, PathBuf};

pub fn apply(state: &mut Bridge, root: &Path, row: Envelope) -> Result<(), String> {
    let Envelope {
        message_id,
        project_id,
        goal_id,
        task_id,
        sender,
        recipient,
        correlation_id,
        artifacts,
        command,
        ..
    } = row;
    if project_id != state.project_id || sender != "orchestrator" || recipient != "bridge" {
        return Err("Command does not match the bound project and imported orchestrator response".into());
    }
    if state.conversation.is_none() {
        return Err("Bind a native Chat conversation before importing commands".into());
    }
    if state.events.iter().any(|event| event.id == message_id) {
        return Ok(());
    }
    if state.events.len() >= 4096 {
        return Err("Project event limit reached".into());
    }
    if goal_id.is_some() && !matches!(&command, Command::CreateGoal(_)) {
        let goal = state.active()?;
        if Some(&goal.id) != goal_id.as_ref() || goal.correlation != correlation_id {
            return Err("Command refers to a stale goal or correlation ID".into());
        }
    }
    let context = match (&task_id, &command) {
        (Some(id), Command::AssignTask(_) | Command::RequestRework(_)) => {
            if state.active()?.tasks.iter().any(|task| task.id == *id) {
                return Err("Task ID has already been used".into());
            }
            root.to_path_buf()
        }
        (Some(id), _) => {
            let task = state
                .active()?
                .tasks
                .iter()
                .find(|task| task.id == *id)
                .ok_or("Unknown task ID")?;
            if goal_id.is_none() {
                return Err("Task commands require a goal ID".into());
            }
            state
                .workers
                .iter()
                .find(|worker| worker.id == task.spec.worker_id)
                .ok_or("Unknown task worker")?
                .workspace
                .clone()
        }
        (None, _) => root.to_path_buf(),
    };
    if artifacts.iter().any(|id| {
        !state
            .artifacts
            .iter()
            .any(|item| item.id == *id && (item.goal_id.is_none() || item.goal_id == goal_id))
    }) {
        return Err("Artifact reference belongs to another goal or does not exist".into());
    }
    let status = match command {
        Command::CreateGoal(contract) => {
            let id = goal_id.as_ref().ok_or("Missing goal ID")?;
            if task_id.is_some()
                || state.goals.iter().any(|goal| goal.id == *id)
                || state.goals.last().is_some_and(|goal| !goal.state.terminal())
                || state.goals.len() >= 64
            {
                return Err("Finish or cancel the current goal before creating a new one".into());
            }
            contract.validate()?;
            state.goals.push(Goal {
                id: id.clone(),
                contract,
                correlation: correlation_id,
                iteration: 1,
                approved_at: None,
                state: GoalState::Discussion,
                review_revision: None,
                review_artifacts: Vec::new(),
                reviews: Vec::new(),
                tasks: Vec::new(),
                scope_baselines: Default::default(),
            });
            if state.native_project.is_some() {
                state.active_conversation = state
                    .conversations
                    .iter()
                    .find(|row| row.previous_id.is_none())
                    .map(|row| row.id.clone());
            }
            "Goal proposed"
        }
        Command::AssignTask(ref spec) | Command::RequestRework(ref spec) => {
            let rework = matches!(command, Command::RequestRework(_));
            let id = task_id.as_ref().ok_or("Missing task ID")?;
            let goal = state.active()?;
            goal.contract.approved_write_paths()?;
            if goal_id.is_none()
                || goal.approved_at.is_none()
                || goal.tasks.len() >= 128
                || !state.workers.iter().any(|worker| worker.id == spec.worker_id)
                || !bounded(&spec.prompt, 16_000)
                || spec.depends_on.len() > 16
                || spec.evidence_paths.len() > files::MAX_FILES
                || spec.evidence_paths.iter().any(|path| !bounded(path, 512))
                || spec
                    .depends_on
                    .iter()
                    .any(|id| !goal.tasks.iter().any(|dep| dep.id == *id))
            {
                return Err("Task requires an approved goal, a bound worker and known dependencies".into());
            }
            if rework
                && (goal.state != GoalState::ReworkRequired
                    || goal.iteration >= state.max_iterations
                    || !goal.tasks.iter().any(|task| {
                        task.spec.worker_id == spec.worker_id
                            && task.iteration == goal.iteration
                            && task.state == TaskState::Completed
                    }))
            {
                return Err(
                    "Rework requires a current failed review, a remaining iteration and the same worker"
                        .into(),
                );
            }
            if !rework && !goal.state.can_queue() {
                return Err("This goal is not ready to queue tasks".into());
            }
            let goal = state.active_mut()?;
            if rework {
                goal.iteration += 1;
                goal.review_revision = None;
                goal.review_artifacts.clear();
            }
            goal.tasks.push(Task {
                id: id.clone(),
                spec: spec.clone(),
                state: TaskState::Queued,
                artifacts: Vec::new(),
                input_artifacts: artifacts,
                attempts: 0,
                run_id: String::new(),
                iteration: goal.iteration,
                turn_id: None,
                turn_requested: false,
                provider_goal_status: None,
                model: None,
                effort: None,
                attempt_settings: Vec::new(),
                tokens: None,
                error: None,
            });
            goal.state = GoalState::Queued;
            if rework {
                "Rework queued"
            } else {
                "Task queued"
            }
        }
        Command::SubmitReview(ref review) | Command::AcceptGoal(ref review) => {
            if goal_id.is_none() {
                return Err("Missing goal ID".into());
            }
            let goal = state.active()?;
            let outcome = check_review(goal, &review.revision, &review.criteria)?;
            if review.criteria.iter().any(|row| {
                row.status == super::protocol::Outcome::Pass
                    && !row.evidence.iter().any(|id| {
                        state
                            .artifacts
                            .iter()
                            .any(|a| a.id == *id && a.producer == "repository")
                    })
            }) {
                return Err("Passing criteria must cite repository or verification evidence in addition to any worker report".into());
            }
            if matches!(command, Command::AcceptGoal(_)) && outcome != GoalState::Accepted {
                return Err("ACCEPT_GOAL requires evidence-backed passes for every criterion".into());
            }
            let goal = state.active_mut()?;
            goal.state = outcome;
            goal.reviews.push(ReviewRecord {
                conversation_id: None,
                at: unix_seconds(),
                revision: review.revision.clone(),
                criteria: review.criteria.clone(),
            });
            "Review recorded"
        }
        Command::RequestFile(ref paths)
        | Command::RequestDirectory(ref paths)
        | Command::ListFiles(ref paths) => {
            if paths.paths.is_empty() || paths.paths.len() > files::MAX_FILES {
                return Err("Use 1–16 paths".into());
            }
            let listing = matches!(command, Command::ListFiles(_));
            let mut paths_to_send: Vec<PathBuf> = Vec::new();
            for raw in &paths.paths {
                let relative = raw.strip_prefix("req:").unwrap_or(raw);
                let path = if relative == "." && listing {
                    context.clone()
                } else {
                    files::resolve(&context, relative)?
                };
                let expected_file = matches!(command, Command::RequestFile(_));
                if expected_file && path.is_file() {
                    paths_to_send.push(path);
                } else if !expected_file && path.is_dir() {
                    paths_to_send.extend(files::collect(&context, &path, !listing)?);
                } else {
                    return Err("Requested path has the wrong type".into());
                }
            }
            paths_to_send.sort();
            paths_to_send.dedup();
            if listing {
                if paths_to_send.len() > 200 {
                    return Err("File listing exceeds the 200-file limit".into());
                }
                let output = paths_to_send
                    .iter()
                    .filter_map(|path| path.strip_prefix(&context).ok())
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                state.delivery(format!("Files for request {message_id}:\n{output}"), vec![])?;
            } else {
                if paths_to_send.len() > files::MAX_FILES {
                    return Err("Too many attachments in one request".into());
                }
                let ids = paths_to_send
                    .iter()
                    .map(|path| {
                        files::stage_file(
                            state,
                            path,
                            goal_id.as_deref(),
                            task_id.as_deref(),
                            "repository",
                            "orchestrator",
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let metadata = ids
                    .iter()
                    .filter_map(|id| state.artifacts.iter().find(|item| item.id == *id))
                    .map(|file| format!("{} — {}", file.id, file.filename))
                    .collect::<Vec<_>>()
                    .join("\n");
                if let Some(goal) = state.goals.last_mut().filter(|goal| {
                    goal_id.as_ref() == Some(&goal.id) && goal.state == GoalState::ReviewPending
                }) {
                    for id in &ids {
                        if !goal.review_artifacts.contains(id) {
                            goal.review_artifacts.push(id.clone());
                        }
                    }
                }
                state.delivery(format!("Attachments for request {message_id}:\n{metadata}"), ids)?;
            }
            "File response queued"
        }
        Command::RequestDiff(_) => {
            let names = crate::chat_worktree::git(
                &context,
                &["diff", "--no-ext-diff", "--no-textconv", "--name-only", "HEAD"],
            )?;
            if names.len() > 32_000 {
                return Err("Change list exceeds the limit; request individual evidence files".into());
            }
            let tracked: Vec<String> = names
                .lines()
                .filter(|name| files::resolve(&context, name).is_ok())
                .map(str::to_owned)
                .collect();
            if tracked.len() > files::MAX_FILES {
                return Err("Diff exceeds the file limit".into());
            }
            let mut args = vec![
                "--literal-pathspecs",
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                "HEAD",
                "--",
            ];
            args.extend(tracked.iter().map(String::as_str));
            let diff = if tracked.is_empty() {
                "No eligible tracked changes.".into()
            } else {
                crate::chat_worktree::git(&context, &args)?
            };
            let id = files::stage(
                state,
                "changes.diff",
                diff.as_bytes(),
                goal_id.as_deref(),
                task_id.as_deref(),
                "repository",
                "orchestrator",
            )?;
            state.delivery(format!("Git diff for request {message_id}."), vec![id])?;
            "Diff queued"
        }
        Command::RequestArtifact(ref reference)
        | Command::SendFile(ref reference)
        | Command::SaveArtifact(ref reference) => {
            if !valid_id(&reference.id)
                || !state.artifacts.iter().any(|item| {
                    item.id == reference.id && (item.goal_id.is_none() || item.goal_id == goal_id)
                })
            {
                return Err("Artifact is not available in this goal".into());
            }
            if matches!(command, Command::RequestArtifact(_)) {
                state.delivery(
                    format!("Artifact for request {message_id}."),
                    vec![reference.id.clone()],
                )?;
            } else if matches!(command, Command::SendFile(_)) {
                let task = task_id.as_ref().ok_or("SEND_FILE requires a queued task")?;
                if !state
                    .artifacts
                    .iter()
                    .any(|artifact| artifact.id == reference.id && artifact.recipient == "worker")
                {
                    return Err("Artifact must be an incoming worker file".into());
                }
                let task = state
                    .active_mut()?
                    .tasks
                    .iter_mut()
                    .find(|row| row.id == *task && row.state == TaskState::Queued)
                    .ok_or("Attach files before the worker turn starts")?;
                if !task.input_artifacts.contains(&reference.id)
                    && task.input_artifacts.len() < files::MAX_FILES
                {
                    task.input_artifacts.push(reference.id.clone());
                }
            }
            "Artifact reference recorded"
        }
        Command::QueryStatus(_) | Command::WaitForAgent(_) => {
            let summary = state
                .goals
                .last()
                .map(|goal| format!("{} · {:?}", goal.id, goal.state))
                .unwrap_or_else(|| "DISCUSSION".into());
            state.delivery(format!("Project {project_id}: {summary}"), vec![])?;
            "Status queued"
        }
        Command::RequireHuman(ref note) | Command::ReportBlocker(ref note) => {
            if goal_id.is_none() || !bounded(&note.text, 8000) {
                return Err("A goal and action description are required".into());
            }
            let goal = state.active_mut()?;
            if goal.state.terminal() || goal.state == GoalState::Discussion {
                return Err("Goal is not executing".into());
            }
            goal.state = if matches!(command, Command::RequireHuman(_)) {
                GoalState::HumanRequired
            } else {
                GoalState::Blocked
            };
            &note.text
        }
        Command::SendMessage(ref note)
        | Command::ReportProgress(ref note)
        | Command::ReportResult(ref note)
        | Command::RequestReview(ref note) => {
            if !bounded(&note.text, 8000) {
                return Err("Invalid message text".into());
            }
            &note.text
        }
    };
    state.event(&message_id, "Imported Chat command", status, goal_id, task_id);
    Ok(())
}
