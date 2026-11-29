use super::{load, protocol::valid_id, Bridge};
use crate::{load_project_store, NexusChat, NexusProject};
use serde::{Deserialize, Serialize};

const NATIVE_BLOCKER: &str = "NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE";
const PLAN_BLOCKER: &str = "CHATGPT_PLAN_DIRECT_FEASIBILITY_UNVERIFIED";

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProductDirector {
    #[default]
    NativeChatgpt,
    ChatgptPlanDirect,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "provider", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConversationRoute {
    NativeChatgpt { blocker: &'static str },
    ChatgptPlanDirect { blocker: &'static str },
    CodexWorker,
}

fn project_route(state: &Bridge, chat: Option<&NexusChat>) -> ConversationRoute {
    if chat.is_some_and(|chat| {
        chat.imported_from
            .as_deref()
            .is_some_and(|source| source.starts_with("codex:"))
            || state.workers.iter().any(|worker| worker.id == chat.id)
    }) {
        return ConversationRoute::CodexWorker;
    }
    match state.product_director {
        ProductDirector::NativeChatgpt => ConversationRoute::NativeChatgpt {
            blocker: state
                .continuation_capabilities()
                .blocked_reason
                .unwrap_or(NATIVE_BLOCKER),
        },
        ProductDirector::ChatgptPlanDirect => ConversationRoute::ChatgptPlanDirect {
            blocker: PLAN_BLOCKER,
        },
    }
}

fn conversation_route(project: &NexusProject, chat: Option<&NexusChat>) -> Result<ConversationRoute, String> {
    if project.id == "nexus-system" && project.system {
        return Ok(ConversationRoute::CodexWorker);
    }
    if !valid_id(&project.id) {
        return Err("Invalid project ID".into());
    }
    Ok(project_route(&load(&project.id)?, chat))
}

#[tauri::command]
pub fn orc_conversation_route(
    project_id: String,
    chat_id: Option<String>,
) -> Result<ConversationRoute, String> {
    let db = load_project_store()?;
    let project = db
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or("Project not found")?;
    let chat = chat_id
        .map(|id| {
            db.chats
                .iter()
                .find(|c| c.id == id && c.project_id == project_id && !c.archived && c.deleted_at.is_none())
                .ok_or("Active conversation not found in this project")
        })
        .transpose()?;
    conversation_route(project, chat)
}

pub(crate) fn ensure_worker_route(project: &NexusProject, chat: Option<&NexusChat>) -> Result<(), String> {
    if !cfg!(windows) {
        return Ok(());
    }
    match conversation_route(project, chat)? {
        ConversationRoute::CodexWorker => Ok(()),
        ConversationRoute::NativeChatgpt { blocker } | ConversationRoute::ChatgptPlanDirect { blocker } => {
            Err(blocker.into())
        }
    }
}

pub(crate) fn ensure_new_dispatch(project_id: &str) -> Result<(), String> {
    if !cfg!(windows) {
        return Ok(());
    }
    let db = load_project_store()?;
    let project = db
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or("Project not found")?;
    ensure_worker_route(project, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn product_route_is_independent_of_binding_model_and_history() {
        let mut state = Bridge::new("project".into());
        let mut chat: NexusChat = serde_json::from_value(json!({
            "id": "chat", "projectId": "project", "title": "Restored", "createdAt": "0", "modelChoice": "auto"
        }))
        .unwrap();
        let native = ConversationRoute::NativeChatgpt {
            blocker: NATIVE_BLOCKER,
        };
        assert_eq!(project_route(&state, None), native);
        assert_eq!(project_route(&state, Some(&chat)), native);
        super::super::continuation::bind(
            &mut state,
            "https://chatgpt.com/g/g-p-project/project",
            "",
            true,
            0,
        )
        .unwrap();
        chat.model_choice = Some("codex/gpt-6.2-sol".into());
        assert_eq!(project_route(&state, Some(&chat)), native);
        state.product_director = ProductDirector::ChatgptPlanDirect;
        let direct = ConversationRoute::ChatgptPlanDirect {
            blocker: PLAN_BLOCKER,
        };
        assert_eq!(project_route(&state, None), direct);
        assert_eq!(project_route(&state, Some(&chat)), direct);
        state.workers.push(super::super::Worker {
            id: "chat".into(),
            name: "Worker".into(),
            workspace: Default::default(),
            thread: None,
        });
        assert_eq!(project_route(&state, None), direct);
        assert_eq!(project_route(&state, Some(&chat)), ConversationRoute::CodexWorker);
        state.workers.clear();
        chat.imported_from = Some("codex:session".into());
        assert_eq!(project_route(&state, Some(&chat)), ConversationRoute::CodexWorker);
    }
}
