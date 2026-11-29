use super::protocol::{
    bounded, valid_id, Command, Decision, Envelope, Outcome, Paths, Review, TaskSpec, PROTOCOL_V1,
};
use super::state::*;
use super::{commands, files};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeProject {
    pub key: String,
    pub url: String,
    pub verification: Verification,
    pub confirmed_at: u64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verification {
    Unverified,
    UserConfirmed,
    UserConfirmedWithMatchingLink,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResponseState {
    NotRequested,
    Prepared,
    AwaitingReview,
    Reviewed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConversationRecord {
    pub id: String,
    pub native_url: Option<String>,
    pub project_key: String,
    pub previous_id: Option<String>,
    pub goal_id: Option<String>,
    pub iteration: usize,
    pub title: String,
    pub purpose: String,
    pub revision: Option<String>,
    pub capsule: Option<Value>,
    pub artifacts: Vec<String>,
    #[serde(default)]
    pub submitted_artifacts: Vec<String>,
    pub membership: Verification,
    pub reasoning: Verification,
    pub response: ResponseState,
    pub at: u64,
    #[serde(default)]
    pub imported: Vec<String>,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Strategy {
    ExistingConversation,
    BranchInProject,
    NewProjectConversation,
    AssistedProject,
    AssistedExisting,
}

pub fn select_strategy(project: bool, autonomous: &[Strategy]) -> Strategy {
    [
        Strategy::ExistingConversation,
        Strategy::BranchInProject,
        Strategy::NewProjectConversation,
    ]
    .into_iter()
    .find(|mode| (project || *mode == Strategy::ExistingConversation) && autonomous.contains(mode))
    .unwrap_or(if project {
        Strategy::AssistedProject
    } else {
        Strategy::AssistedExisting
    })
}

#[derive(Serialize)]
pub struct Capabilities {
    pub strategy: Strategy,
    pub autonomous: bool,
    pub blocked_reason: Option<&'static str>,
    pub routing_mode: RoutingMode,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutingMode {
    #[default]
    Auto,
    StandaloneNew,
    ContinueActive,
    ProjectBound,
}

impl Bridge {
    pub fn continuation_capabilities(&self) -> Capabilities {
        // A strategy only enters this list when a registered transport guarantees the full cycle.
        Capabilities {
            strategy: select_strategy(self.native_project.is_some(), &[]),
            autonomous: false,
            blocked_reason: Some("NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE"),
            routing_mode: self.routing_mode,
        }
    }
}

fn project_key(part: &str) -> Option<String> {
    let tail = part.strip_prefix("g-p-").filter(|tail| valid_id(tail))?;
    if let Some(id) = tail
        .get(..32)
        .filter(|id| id.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        if tail.len() == 32 || tail.as_bytes().get(32) == Some(&b'-') {
            return Some(format!("g-p-{}", id.to_ascii_lowercase()));
        }
    }
    Some(part.to_owned())
}

pub fn project_link(url: &str) -> Result<(String, String), String> {
    let fail = || "Use the project link copied from the native ChatGPT project".to_string();
    let url = chatgpt_url(url).ok_or_else(fail)?;
    let parts: Vec<_> = url.path().trim_end_matches('/').split('/').skip(1).collect();
    let key = match parts.as_slice() {
        ["g", id, "project"] => project_key(id).ok_or_else(fail)?,
        _ => return Err(fail()),
    };
    Ok((key, format!("https://chatgpt.com/g/{}/project", parts[1])))
}

pub fn chatgpt_url(url: &str) -> Option<tauri::Url> {
    let url = tauri::Url::parse(url.trim()).ok()?;
    (url.scheme() == "https"
        && url.host_str() == Some("chatgpt.com")
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none())
    .then_some(url)
}

fn chat_parts(url: &str) -> Result<(Option<String>, String), String> {
    let url = conversation(url)?;
    let parts: Vec<_> = url
        .strip_prefix("https://chatgpt.com/")
        .unwrap_or_default()
        .trim_end_matches('/')
        .split('/')
        .collect();
    match parts.as_slice() {
        ["g", id, "c", chat] => Ok((project_key(id), (*chat).to_owned())),
        ["c", chat] => Ok((None, (*chat).to_owned())),
        _ => Err("Invalid native Chat conversation".into()),
    }
}

pub fn same_chat(a: &str, b: &str) -> bool {
    matches!((chat_parts(a), chat_parts(b)), (Ok((_, first)), Ok((_, second))) if first == second)
}

fn membership(project: &NativeProject, url: &str, confirmed: bool) -> Result<Verification, String> {
    let (key, _) = chat_parts(url)?;
    if key.as_ref().is_some_and(|key| key != &project.key) {
        return Err("The conversation link refers to a different ChatGPT project".into());
    }
    if !confirmed {
        return Err("Confirm that the conversation is listed inside the bound native ChatGPT project".into());
    }
    Ok(if key.is_some() {
        Verification::UserConfirmedWithMatchingLink
    } else {
        Verification::UserConfirmed
    })
}

pub fn bind(state: &mut Bridge, url: &str, primary: &str, confirmed: bool, now: u64) -> Result<(), String> {
    if !confirmed {
        return Err("Confirm the native ChatGPT project before binding it".into());
    }
    let (key, url) = project_link(url)?;
    let primary = if primary.trim().is_empty() {
        state.conversation.clone()
    } else {
        Some(conversation(primary)?)
    };
    let project = NativeProject {
        key,
        url,
        verification: Verification::UserConfirmed,
        confirmed_at: now,
    };
    let proof = primary
        .as_deref()
        .map(|primary| membership(&project, primary, confirmed))
        .transpose()?
        .unwrap_or(Verification::Unverified);
    if let Some(existing) = &state.native_project {
        if existing.key != project.key {
            return Err("This local project already has a different permanent ChatGPT binding".into());
        }
        if let Some(current) = &state.conversation {
            if primary.as_deref().is_some_and(|primary| same_chat(current, primary)) {
                return Ok(());
            }
            return Err("The primary discussion conversation is already recorded".into());
        }
        let Some(primary) = primary else { return Ok(()) };
        let record = state
            .conversations
            .iter_mut()
            .find(|row| row.purpose == "PRODUCT_DISCUSSION" && row.project_key == existing.key)
            .ok_or("The product discussion record is missing")?;
        record.native_url = Some(primary.clone());
        record.membership = proof;
        state.conversation = Some(primary);
        return Ok(());
    }
    if state
        .goals
        .last()
        .is_some_and(|goal| !goal.state.terminal() && goal.approved_at.is_some())
    {
        return Err("Finish the active goal before changing its continuation strategy".into());
    }
    if state
        .conversation
        .as_ref()
        .is_some_and(|url| !primary.as_deref().is_some_and(|primary| same_chat(url, primary)))
        && (!state.goals.is_empty() || !state.deliveries.is_empty())
    {
        return Err("Use the existing primary discussion conversation when migrating this project".into());
    }
    let id = format!(
        "primary-{}",
        files::sha(format!("{}:{}", state.project_id, project.key).as_bytes())
    );
    state.conversations.push(ConversationRecord {
        id: id.clone(),
        native_url: primary.clone(),
        project_key: project.key.clone(),
        previous_id: None,
        goal_id: None,
        iteration: 0,
        title: "Product discussion".into(),
        purpose: "PRODUCT_DISCUSSION".into(),
        revision: None,
        capsule: None,
        artifacts: vec![],
        submitted_artifacts: vec![],
        membership: proof,
        reasoning: Verification::Unverified,
        response: ResponseState::NotRequested,
        at: now,
        imported: vec![],
    });
    state.conversation = primary;
    state.active_conversation = Some(id);
    state.native_project = Some(project);
    Ok(())
}

fn review_capsule(state: &Bridge, goal: &Goal, project: &NativeProject, id: &str, at: u64) -> Value {
    let previous = goal.reviews.last();
    let decisions: Vec<_> = previous.into_iter().flat_map(|review| &review.criteria).map(|row| json!({
        "id": row.id, "status": row.status, "finding_excerpt": row.reason.chars().take(640).collect::<String>(),
        "evidence":row.evidence,
    })).collect();
    let current: Vec<_> = goal.contract.criteria.iter().map(|criterion| json!({
        "id":criterion.id, "status":previous.filter(|review| Some(review.revision.as_str()) == goal.review_revision.as_deref())
            .and_then(|review| review.criteria.iter().find(|row| row.id == criterion.id)).map(|row| row.status).unwrap_or(Outcome::Pending),
    })).collect();
    let evidence: Vec<_> = goal
        .review_artifacts
        .iter()
        .filter_map(|id| state.artifacts.iter().find(|item| item.id == *id))
        .map(
            |item| json!({"id":item.id,"filename":item.filename,"producer":item.producer,"sha256":item.hash}),
        )
        .collect();
    let workers: Vec<_> = goal.tasks.iter().filter(|task| task.iteration == goal.iteration)
        .map(|task| json!({"task_id":task.id,"worker_id":task.spec.worker_id,"evidence_paths":task.spec.evidence_paths})).collect();
    let questions: Vec<_> = previous
        .into_iter()
        .flat_map(|review| &review.criteria)
        .filter(|row| {
            matches!(
                row.status,
                Outcome::Pending | Outcome::HumanRequired | Outcome::Blocked
            )
        })
        .map(|row| json!({"id":row.id,"finding_excerpt":row.reason.chars().take(640).collect::<String>()}))
        .collect();
    json!({
        "capsule_version":"nexus-chatgpt-context/1","protocol_version":PROTOCOL_V1,"capsule_id":id,
        "project_id":state.project_id,"native_project_key":project.key,"goal_id":goal.id,"iteration":goal.iteration,
        "approved_contract":goal.contract,"approved_at":goal.approved_at,"current_criteria":current,
        "previous_review":previous.map(|review| json!({"revision":review.revision,"criteria":decisions})),
        "previous_decisions":{"approval":"OWNER_APPROVED","prior_review_count":goal.reviews.len()},
        "implementation_revision":goal.review_revision,"worker_assignments":workers,
        "evidence":evidence,"unresolved_questions":questions,
        "remaining_budget":{"additional_iterations":state.max_iterations.saturating_sub(goal.iteration),
            "execution_seconds_at_preparation":goal.approved_at.map(|start| (start + 60 * state.run_minutes).saturating_sub(at))},
        "next_action":"INDEPENDENT_REVIEW",
    })
}

pub fn queue(state: &mut Bridge, now: u64) -> Result<(), String> {
    let project = state
        .native_project
        .as_ref()
        .ok_or("ChatGPT project is not bound")?;
    let goal = state.active()?;
    let revision = goal
        .review_revision
        .as_deref()
        .ok_or("Review has no implementation revision")?;
    let id = format!(
        "review-{}",
        files::sha(format!("{}:{}:{}:{}", state.project_id, goal.id, goal.iteration, revision).as_bytes())
    );
    if state.conversations.iter().any(|row| row.id == id) {
        return Ok(());
    }
    let capsule = review_capsule(state, goal, project, &id, now);
    let title = format!("{} — review {}", goal.id, goal.iteration);
    let example = json!({"capsule_id":id,"project_id":state.project_id,"goal_id":goal.id,"revision":revision,
        "criteria":[{"id":goal.contract.criteria.first().map(|row| row.id.as_str()).unwrap_or(""),
            "status":"PENDING","reason":"Describe what was verified or what is missing","evidence":[]} ]});
    let text = format!(
        "{}\n\nConversation title: {}\n\nContext capsule:\n```json\n{}\n```\n\nResponse format (return a full criteria array):\n```json\n{}\n```\n\nOptional fields: file_requests is an array of {{\"task_id\":\"task from capsule\",\"paths\":[\"relative/file\"]}}. correction is {{\"worker_id\":\"existing worker ID\",\"prompt\":\"specific correction\",\"evidence_paths\":[\"relative/file\"]}}. Submit a correction only for failed criteria and while another iteration is available. Attachments are named with their artifact ID.",
        include_str!("../../../../prompts/CHATGPT_PROJECT_CONTINUATION.md"), title, capsule, example
    );
    let record = ConversationRecord {
        id: id.clone(),
        native_url: None,
        project_key: project.key.clone(),
        previous_id: state.active_conversation.clone(),
        goal_id: Some(goal.id.clone()),
        iteration: goal.iteration,
        title,
        purpose: if goal.iteration == 1 {
            "IMPLEMENTATION_REVIEW"
        } else {
            "REWORK_REVIEW"
        }
        .into(),
        revision: Some(revision.to_owned()),
        capsule: Some(capsule),
        artifacts: goal.review_artifacts.clone(),
        submitted_artifacts: vec![],
        membership: Verification::Unverified,
        reasoning: Verification::Unverified,
        response: ResponseState::Prepared,
        at: now,
        imported: vec![],
    };
    let artifacts = record.artifacts.clone();
    let url = project.url.clone();
    state.enqueue_delivery(url, text, artifacts, Some(id.clone()))?;
    state.conversations.push(record);
    state.active_conversation = Some(id);
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FileRequest {
    pub task_id: String,
    pub paths: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    pub worker_id: String,
    pub prompt: String,
    #[serde(default)]
    pub evidence_paths: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub capsule_id: String,
    pub project_id: String,
    pub goal_id: String,
    pub revision: String,
    pub criteria: Vec<Decision>,
    #[serde(default)]
    pub correction: Option<Correction>,
    #[serde(default)]
    pub file_requests: Vec<FileRequest>,
}

pub fn parse_report(input: &str) -> Result<Report, String> {
    if !bounded(input, 96 * 1024) {
        return Err("Review is empty or too large".into());
    }
    let input = input.trim();
    let body = input
        .strip_prefix("```json\r\n")
        .or_else(|| input.strip_prefix("```json\n"))
        .and_then(|inner| inner.strip_suffix("```"))
        .unwrap_or(input);
    serde_json::from_str(body).map_err(|e| format!("Copy the complete structured review: {e}"))
}

pub fn confirm(
    state: &mut Bridge,
    id: &str,
    url: &str,
    confirmed: bool,
    extra_high: bool,
) -> Result<(), String> {
    let project = state
        .native_project
        .as_ref()
        .ok_or("ChatGPT project is not bound")?;
    let proof = membership(project, url, confirmed)?;
    let url = conversation(url)?;
    if state.active_conversation.as_deref() != Some(id) {
        return Err("This continuation is stale".into());
    }
    let goal = state.active()?;
    if goal.state != GoalState::ReviewPending {
        return Err("The goal is not waiting for a review".into());
    }
    if state.conversations.iter().any(|row| {
        row.id != id
            && row
                .native_url
                .as_ref()
                .is_some_and(|existing| same_chat(existing, &url))
    }) {
        return Err("Use a separate conversation in the bound ChatGPT project".into());
    }
    let record = state
        .conversations
        .iter_mut()
        .find(|row| row.id == id && row.capsule.is_some())
        .ok_or("Continuation record is missing")?;
    if record
        .native_url
        .as_ref()
        .is_some_and(|existing| !same_chat(existing, &url))
    {
        return Err("This review already has a conversation. Reopen the recorded conversation".into());
    }
    if record.response == ResponseState::Reviewed {
        return Err("This continuation has already been reviewed".into());
    }
    record.native_url = Some(url);
    record.membership = proof;
    record.reasoning = if extra_high {
        Verification::UserConfirmed
    } else {
        Verification::Unverified
    };
    record.response = ResponseState::AwaitingReview;
    Ok(())
}

pub fn import(
    state: &mut Bridge,
    root: &Path,
    url: &str,
    confirmed: bool,
    extra_high: bool,
    evidence_sent: bool,
    report: Report,
) -> Result<(), String> {
    let id = report.capsule_id.clone();
    let digest = files::sha(&serde_json::to_vec(&report).map_err(|e| e.to_string())?);
    let record = state
        .conversations
        .iter()
        .find(|row| row.id == id && row.capsule.is_some())
        .ok_or("Review capsule is unknown")?;
    if report.project_id != state.project_id
        || record.goal_id.as_deref() != Some(&report.goal_id)
        || record.revision.as_deref() != Some(&report.revision)
    {
        return Err("Review must match the project, goal and implementation revision in the capsule".into());
    }
    if record.imported.contains(&digest)
        && record
            .native_url
            .as_ref()
            .is_some_and(|link| same_chat(link, url))
    {
        membership(
            state
                .native_project
                .as_ref()
                .ok_or("ChatGPT project is not bound")?,
            url,
            confirmed,
        )?;
        return Ok(());
    }
    if record.imported.len() >= 32 || report.file_requests.len() > 4 {
        return Err("Review exchange limit reached".into());
    }
    let goal = state.active()?;
    if goal.id != report.goal_id || goal.iteration != record.iteration || goal.approved_at.is_none() {
        return Err("The approved goal has moved on from this review".into());
    }
    let outcome = check_review(goal, &report.revision, &report.criteria)?;
    let wants_files = !report.file_requests.is_empty();
    if (wants_files
        && (!matches!(outcome, GoalState::ReviewPending | GoalState::ReworkRequired)
            || !report.criteria.iter().any(|row| row.status == Outcome::Pending)))
        || (report.correction.is_some() && (wants_files || outcome != GoalState::ReworkRequired))
    {
        return Err("File requests require pending criteria. Corrections require a failed review".into());
    }
    if outcome == GoalState::ReworkRequired
        && !wants_files
        && goal.iteration < state.max_iterations
        && report.correction.is_none()
    {
        return Err("Include a corrective task for this failed review so Codex can resume".into());
    }
    let correlation = goal.correlation.clone();
    let existing_paths = report
        .correction
        .as_ref()
        .and_then(|correction| {
            goal.tasks
                .iter()
                .rev()
                .find(|task| task.iteration == goal.iteration && task.spec.worker_id == correction.worker_id)
                .map(|task| task.spec.evidence_paths.clone())
        })
        .unwrap_or_default();
    let project_id = state.project_id.clone();
    let goal_id = report.goal_id;
    let envelope = |suffix: &str, task_id, command| Envelope {
        protocol: PROTOCOL_V1.into(),
        message_id: format!("project-{digest}-{suffix}"),
        project_id: project_id.clone(),
        goal_id: Some(goal_id.clone()),
        task_id,
        sender: "orchestrator".into(),
        recipient: "bridge".into(),
        correlation_id: correlation.clone(),
        artifacts: vec![],
        command,
    };
    confirm(state, &id, url, confirmed, extra_high)?;
    commands::apply(
        state,
        root,
        envelope(
            "review",
            None,
            Command::SubmitReview(Review {
                revision: report.revision,
                criteria: report.criteria,
            }),
        ),
    )?;
    let stored_review = state
        .active_mut()?
        .reviews
        .last_mut()
        .ok_or("Review was not recorded")?;
    stored_review.conversation_id = Some(id.clone());
    if wants_files {
        state.active_mut()?.state = GoalState::ReviewPending;
    }
    let first_followup = state.deliveries.len();
    for (index, request) in report.file_requests.into_iter().enumerate() {
        if !valid_id(&request.task_id) {
            return Err("Invalid evidence task ID".into());
        }
        commands::apply(
            state,
            root,
            envelope(
                &format!("files-{index}"),
                Some(request.task_id),
                Command::RequestFile(Paths { paths: request.paths }),
            ),
        )?;
    }
    let destination = conversation(url)?;
    for item in &mut state.deliveries[first_followup..] {
        item.conversation = destination.clone();
        item.text.push_str("\n\nReview the same revision and return the complete JSON response using the original capsule ID.");
    }
    if let Some(correction) = report.correction {
        commands::apply(
            state,
            root,
            envelope(
                "rework",
                Some(format!("rework-{digest}")),
                Command::RequestRework(TaskSpec {
                    worker_id: correction.worker_id,
                    prompt: correction.prompt,
                    depends_on: vec![],
                    evidence_paths: if correction.evidence_paths.is_empty() {
                        existing_paths
                    } else {
                        correction.evidence_paths
                    },
                }),
            ),
        )?;
    }
    let record = state
        .conversations
        .iter_mut()
        .find(|row| row.id == id)
        .ok_or("Conversation is missing")?;
    if evidence_sent {
        record.submitted_artifacts.clone_from(&record.artifacts);
    }
    record.imported.push(digest);
    if !wants_files && outcome != GoalState::ReviewPending {
        record.response = ResponseState::Reviewed;
    }
    for item in state
        .deliveries
        .iter_mut()
        .filter(|item| item.continuation_id.as_deref() == Some(&id))
    {
        item.state = DeliveryState::Acknowledged;
    }
    Ok(())
}
