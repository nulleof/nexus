use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub(super) const PROTOCOL_V1: &str = "nexus-chatgpt/1";
const LEGACY_PROTOCOL_V1: &str = concat!("codex", "orc", "/1");

#[derive(Clone, Debug, Serialize)]
pub struct Envelope {
    pub protocol: String,
    pub message_id: String,
    pub project_id: String,
    pub goal_id: Option<String>,
    pub task_id: Option<String>,
    pub sender: String,
    pub recipient: String,
    pub correlation_id: String,
    pub artifacts: Vec<String>,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEnvelope {
    protocol: String,
    message_id: String,
    project_id: String,
    goal_id: Option<String>,
    task_id: Option<String>,
    sender: String,
    recipient: String,
    correlation_id: String,
    #[serde(default)]
    artifacts: Vec<String>,
    #[serde(rename = "type")]
    kind: String,
    payload: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(
    tag = "type",
    content = "payload",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum Command {
    CreateGoal(Contract),
    AssignTask(TaskSpec),
    RequestRework(TaskSpec),
    SubmitReview(Review),
    AcceptGoal(Review),
    RequestFile(Paths),
    RequestDirectory(Paths),
    ListFiles(Paths),
    RequestArtifact(ArtifactRef),
    RequestDiff(Empty),
    SendMessage(Note),
    SendFile(ArtifactRef),
    SaveArtifact(ArtifactRef),
    QueryStatus(Empty),
    WaitForAgent(Empty),
    ReportProgress(Note),
    ReportResult(Note),
    RequestReview(Note),
    RequireHuman(Note),
    ReportBlocker(Note),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Paths {
    pub paths: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub objective: String,
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_paths: Option<Vec<String>>,
    #[serde(default)]
    pub constraints: String,
    pub criteria: Vec<Criterion>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub description: String,
    pub method: String,
    pub evidence: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TaskSpec {
    pub worker_id: String,
    pub prompt: String,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub evidence_paths: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub revision: String,
    pub criteria: Vec<Decision>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub id: String,
    pub status: Outcome,
    pub reason: String,
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Outcome {
    Pass,
    Fail,
    Pending,
    Blocked,
    HumanRequired,
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
        && value != "."
        && value != ".."
}

pub fn bounded(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.contains('\0')
}

impl Contract {
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        if !bounded(&self.objective, 4000)
            || !bounded(&self.scope, 8000)
            || self.constraints.len() > 8000
            || self.criteria.is_empty()
            || self.criteria.len() > 32
            || self.criteria.iter().any(|row| {
                !valid_id(&row.id)
                    || !ids.insert(&row.id)
                    || !bounded(&row.description, 1000)
                    || !bounded(&row.method, 1000)
                    || !bounded(&row.evidence, 1000)
            })
        {
            return Err("Invalid goal or acceptance criteria".into());
        }
        if let Some(paths) = &self.write_paths {
            let mut unique = BTreeSet::new();
            if paths.len() > 128
                || paths.iter().any(|path| {
                    path.len() > 512
                        || path.contains('\u{fffd}')
                        || !path.split('/').all(super::files::safe_name)
                        || !unique.insert(path.to_lowercase())
                })
            {
                return Err("Use unique exact repository-relative write paths with forward slashes".into());
            }
        }
        Ok(())
    }

    pub fn approved_write_paths(&self) -> Result<&[String], String> {
        self.write_paths.as_deref().ok_or_else(|| {
            "This goal needs explicit write_paths before work can continue. Review its scope and submit a new contract.".into()
        })
    }
}

pub fn parse(input: &str) -> Result<Vec<Envelope>, String> {
    if !bounded(input, 96 * 1024) {
        return Err("Protocol input is empty or too large".into());
    }
    let input = input.trim();
    let batch: Vec<RawEnvelope> = if input.starts_with('[') {
        serde_json::from_str(input).map_err(|e| e.to_string())?
    } else {
        vec![serde_json::from_str(input).map_err(|e| e.to_string())?]
    };
    let mut ids = BTreeSet::new();
    if batch.is_empty() || batch.len() > 16 {
        return Err("A protocol batch must contain 1–16 commands".into());
    }
    for item in &batch {
        if !matches!(item.protocol.as_str(), PROTOCOL_V1 | LEGACY_PROTOCOL_V1)
            || !ids.insert(&item.message_id)
            || [&item.message_id, &item.project_id, &item.correlation_id]
                .into_iter()
                .any(|id| !valid_id(id))
            || [&item.goal_id, &item.task_id]
                .into_iter()
                .flatten()
                .any(|id| !valid_id(id))
            || item.artifacts.len() > 16
            || item.artifacts.iter().any(|id| !valid_id(id))
        {
            return Err("Invalid protocol envelope or duplicate message ID in batch".into());
        }
    }
    batch
        .into_iter()
        .map(|row| {
            let command = serde_json::from_value(serde_json::json!({"type":row.kind,"payload":row.payload}))
                .map_err(|error| error.to_string())?;
            Ok(Envelope {
                protocol: PROTOCOL_V1.into(),
                message_id: row.message_id,
                project_id: row.project_id,
                goal_id: row.goal_id,
                task_id: row.task_id,
                sender: row.sender,
                recipient: row.recipient,
                correlation_id: row.correlation_id,
                artifacts: row.artifacts,
                command,
            })
        })
        .collect()
}
