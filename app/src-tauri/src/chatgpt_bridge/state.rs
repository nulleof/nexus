use super::continuation::{ConversationRecord, NativeProject, RoutingMode};
use super::protocol::{bounded, valid_id, Contract, Decision, Outcome, TaskSpec};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bridge {
    pub project_id: String,
    pub conversation: Option<String>,
    pub extra_high_attested: bool,
    #[serde(default)]
    pub native_project: Option<NativeProject>,
    #[serde(default)]
    pub active_conversation: Option<String>,
    #[serde(default)]
    pub conversations: Vec<ConversationRecord>,
    #[serde(default)]
    pub routing_mode: RoutingMode,
    #[serde(default)]
    pub product_director: super::ProductDirector,
    pub account_id: String,
    #[serde(default)]
    pub reasoning_mode: Option<String>,
    pub run_minutes: u64,
    pub max_workers: usize,
    pub max_iterations: usize,
    pub workers: Vec<Worker>,
    pub goals: Vec<Goal>,
    pub artifacts: Vec<Artifact>,
    pub deliveries: Vec<Delivery>,
    pub events: Vec<Event>,
}

impl Bridge {
    pub fn new(project_id: String) -> Self {
        Self {
            project_id,
            conversation: None,
            extra_high_attested: false,
            native_project: None,
            active_conversation: None,
            conversations: Vec::new(),
            routing_mode: RoutingMode::Auto,
            product_director: super::ProductDirector::default(),
            account_id: "default".into(),
            reasoning_mode: None,
            run_minutes: 60,
            max_workers: 1,
            max_iterations: 5,
            workers: Vec::new(),
            goals: Vec::new(),
            artifacts: Vec::new(),
            deliveries: Vec::new(),
            events: Vec::new(),
        }
    }

    pub fn event(&mut self, id: &str, kind: &str, detail: &str, goal: Option<String>, task: Option<String>) {
        self.events.push(Event {
            id: id.to_string(),
            at: unix_seconds(),
            kind: kind.to_string(),
            detail: detail.to_string(),
            goal_id: goal,
            task_id: task,
        });
    }

    pub fn active(&self) -> Result<&Goal, String> {
        self.goals
            .last()
            .ok_or_else(|| "Create a Product Goal first".into())
    }

    pub fn active_mut(&mut self) -> Result<&mut Goal, String> {
        self.goals
            .last_mut()
            .ok_or_else(|| "Create a Product Goal first".into())
    }

    pub fn delivery(&mut self, text: String, artifacts: Vec<String>) -> Result<(), String> {
        let conversation = self
            .conversation
            .clone()
            .ok_or("Bind a native Chat conversation first")?;
        self.enqueue_delivery(conversation, text, artifacts, None)
    }

    pub fn enqueue_delivery(
        &mut self,
        conversation: String,
        text: String,
        artifacts: Vec<String>,
        continuation_id: Option<String>,
    ) -> Result<(), String> {
        if self.deliveries.len() >= 512 {
            return Err("Project delivery history limit reached".into());
        }
        self.deliveries.push(Delivery {
            id: crate::project_id(),
            conversation,
            continuation_id,
            text,
            artifacts,
            at: unix_seconds(),
            state: DeliveryState::Pending,
        });
        Ok(())
    }

    pub fn recover(&mut self) -> bool {
        let mut changed = false;
        if let Some(goal) = self.goals.last_mut() {
            for task in &mut goal.tasks {
                if task.state == TaskState::Running && !super::is_live(&task.run_id) {
                    if task.turn_requested || task.turn_id.is_some() {
                        task.state = TaskState::RecoveryRequired;
                        if !goal.state.terminal() {
                            goal.state = GoalState::RecoveryRequired;
                        }
                    } else {
                        task.state = if goal.state.terminal() {
                            TaskState::Interrupted
                        } else {
                            TaskState::Queued
                        };
                    }
                    changed = true;
                }
            }
        }
        for delivery in &mut self.deliveries {
            if delivery.state == DeliveryState::Prepared && !super::prepared_here(&delivery.id) {
                delivery.state = DeliveryState::Uncertain;
                changed = true;
            }
        }
        changed
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Worker {
    pub id: String,
    pub name: String,
    pub workspace: PathBuf,
    pub thread: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub contract: Contract,
    pub correlation: String,
    pub iteration: usize,
    pub approved_at: Option<u64>,
    pub state: GoalState,
    pub review_revision: Option<String>,
    pub review_artifacts: Vec<String>,
    pub reviews: Vec<ReviewRecord>,
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub scope_baselines: BTreeMap<PathBuf, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReviewRecord {
    #[serde(default)]
    pub conversation_id: Option<String>,
    pub at: u64,
    pub revision: String,
    pub criteria: Vec<Decision>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GoalState {
    Discussion,
    Approved,
    Queued,
    Implementing,
    ReviewPending,
    ReworkRequired,
    Accepted,
    HumanRequired,
    Blocked,
    Paused,
    Cancelled,
    RecoveryRequired,
}

impl GoalState {
    pub fn can_queue(self) -> bool {
        matches!(self, Self::Approved | Self::Queued | Self::Implementing)
    }

    pub fn terminal(self) -> bool {
        matches!(self, Self::Accepted | Self::Cancelled)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub spec: TaskSpec,
    pub state: TaskState,
    pub artifacts: Vec<String>,
    #[serde(default)]
    pub input_artifacts: Vec<String>,
    #[serde(default)]
    pub attempts: u8,
    pub run_id: String,
    pub iteration: usize,
    pub turn_id: Option<String>,
    #[serde(default)]
    pub turn_requested: bool,
    pub provider_goal_status: Option<String>,
    pub model: Option<String>,
    pub effort: Option<String>,
    #[serde(default)]
    pub attempt_settings: Vec<AttemptSettings>,
    pub tokens: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttemptSettings {
    pub attempt: u8,
    pub model: String,
    pub effort: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskState {
    Queued,
    Running,
    Completed,
    Interrupted,
    Error,
    RecoveryRequired,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Artifact {
    pub id: String,
    pub project_id: String,
    pub goal_id: Option<String>,
    pub task_id: Option<String>,
    pub producer: String,
    pub filename: String,
    pub content_type: String,
    pub size: usize,
    pub hash: String,
    pub revision: String,
    pub at: u64,
    pub recipient: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Delivery {
    pub id: String,
    pub conversation: String,
    #[serde(default)]
    pub continuation_id: Option<String>,
    pub text: String,
    pub artifacts: Vec<String>,
    pub at: u64,
    pub state: DeliveryState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeliveryState {
    Pending,
    Prepared,
    Uncertain,
    Acknowledged,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub at: u64,
    pub kind: String,
    pub detail: String,
    pub goal_id: Option<String>,
    pub task_id: Option<String>,
}

pub fn conversation(url: &str) -> Result<String, String> {
    let fail = || "Use an existing conversation link from https://chatgpt.com".to_string();
    let mut url = super::continuation::chatgpt_url(url).ok_or_else(fail)?;
    let parts: Vec<_> = url.path().trim_end_matches('/').split('/').skip(1).collect();
    let conversation = match parts.as_slice() {
        ["c", id] => *id,
        ["g", project, "c", id] if project.starts_with("g-p-") && valid_id(project) => *id,
        _ => return Err(fail()),
    };
    if !valid_id(conversation) || conversation.len() < 8 {
        return Err(fail());
    }
    url.set_query(None);
    url.set_fragment(None);
    Ok(url.into())
}

pub fn check_review(goal: &Goal, revision: &str, rows: &[Decision]) -> Result<GoalState, String> {
    if goal.state != GoalState::ReviewPending || goal.review_revision.as_deref() != Some(revision) {
        return Err("Review is stale or the goal is not awaiting a review".into());
    }
    let expected: std::collections::BTreeSet<_> = goal.contract.criteria.iter().map(|row| &row.id).collect();
    let received: std::collections::BTreeSet<_> = rows.iter().map(|row| &row.id).collect();
    if received != expected || rows.len() != expected.len() {
        return Err("Review must contain exactly one decision per criterion".into());
    }
    for row in rows {
        if !bounded(&row.reason, 4000)
            || row.evidence.len() > 16
            || row.evidence.iter().any(|id| !goal.review_artifacts.contains(id))
            || (row.status == Outcome::Pass && row.evidence.is_empty())
        {
            return Err("Review needs reasoning and evidence for the current revision".into());
        }
    }
    let has = |status| rows.iter().any(|r| r.status == status);
    Ok(if has(Outcome::Blocked) {
        GoalState::Blocked
    } else if has(Outcome::Fail) {
        GoalState::ReworkRequired
    } else if has(Outcome::HumanRequired) {
        GoalState::HumanRequired
    } else if has(Outcome::Pending) {
        GoalState::ReviewPending
    } else {
        GoalState::Accepted
    })
}

pub fn plain_local(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
            && path.is_absolute()
    }
    #[cfg(not(windows))]
    path.is_absolute()
}

pub fn validate_workspace(path: &Path) -> Result<PathBuf, String> {
    if !plain_local(path) {
        return Err("Workspace must be a local absolute path".into());
    }
    let path = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    if !plain_local(&path) || !path.is_dir() || path.parent().is_none() {
        return Err("Choose a local repository directory".into());
    }
    let git_root = crate::chat_worktree::git(&path, &["rev-parse", "--show-toplevel"])?;
    let git_root = std::fs::canonicalize(git_root.trim()).map_err(|e| e.to_string())?;
    if path != git_root {
        return Err("Choose the repository root or a linked Git worktree".into());
    }
    Ok(path)
}
